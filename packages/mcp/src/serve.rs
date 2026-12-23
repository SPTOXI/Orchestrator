//! The Orchestrator's tools over MCP (ADR-0021), for the AIs that run as
//! CLI programs on the user's subscription (Claude Code, Codex, Gemini
//! CLI): they get one URL per turn, `http://127.0.0.1:<port>/t/<token>`,
//! and every tool they call there goes through that turn's
//! [`TurnContext`] — the autonomy gate, the locks, the history — exactly
//! as an API model's would.
//!
//! Streamable HTTP, answering with JSON (no server-initiated stream). Only
//! loopback, and only with the turn's random token.

use orchestrator_core::{render_for_model, truncate_for_model};
use orchestrator_providers::TurnContext;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Largest request body read (bytes).
const MAX_BODY: usize = 16 * 1024 * 1024;
/// Tool results longer than this are cut before going to the CLI (as for
/// the API providers; the full result stays in the history).
const MAX_RESULT_CHARS: usize = 40_000;

/// The tool name a CLI sees: `.` is not allowed everywhere, `__` is.
pub fn wire_name(name: &str) -> String {
    name.replace('.', "__")
}

fn tool_name(wire: &str) -> String {
    wire.replace("__", ".")
}

/// The local MCP endpoint. Cheap to clone.
#[derive(Clone)]
pub struct ToolServer {
    addr: SocketAddr,
    routes: Arc<Mutex<HashMap<String, TurnContext>>>,
}

/// A turn's URL; dropping it closes the URL.
pub struct Route {
    pub url: String,
    token: String,
    routes: Arc<Mutex<HashMap<String, TurnContext>>>,
}

impl Drop for Route {
    fn drop(&mut self) {
        self.routes.lock().remove(&self.token);
    }
}

impl ToolServer {
    /// Listens on a free loopback port.
    pub async fn start() -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let routes: Arc<Mutex<HashMap<String, TurnContext>>> = Arc::default();
        let server = Self { addr, routes };
        let accepting = server.clone();
        tokio::spawn(async move {
            loop {
                let Ok((socket, _)) = listener.accept().await else {
                    return;
                };
                let this = accepting.clone();
                tokio::spawn(async move {
                    let _ = this.serve(socket).await;
                });
            }
        });
        Ok(server)
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// A URL for one turn's tools.
    pub fn route(&self, ctx: TurnContext) -> Route {
        // Two v7 ids: 148 random bits.
        let token = format!(
            "{}{}",
            uuid::Uuid::now_v7().simple(),
            uuid::Uuid::now_v7().simple()
        );
        self.routes.lock().insert(token.clone(), ctx);
        Route {
            url: format!("http://{}/t/{token}", self.addr),
            token,
            routes: self.routes.clone(),
        }
    }

    async fn serve(&self, mut socket: TcpStream) -> std::io::Result<()> {
        // Keep-alive: several requests may come on one connection.
        loop {
            let Some((method, path, body)) = read_request(&mut socket).await? else {
                return Ok(());
            };
            let ctx = path
                .strip_prefix("/t/")
                .map(|t| t.trim_end_matches('/'))
                .and_then(|token| self.routes.lock().get(token).cloned());
            let (status, payload) = match (method.as_str(), ctx) {
                (_, None) => (404, json!({"error": "unknown or finished turn"}).to_string()),
                ("POST", Some(ctx)) => match serde_json::from_slice::<Value>(&body) {
                    Ok(message) => match handle(&ctx, message).await {
                        Some(reply) => (200, reply.to_string()),
                        None => (202, String::new()),
                    },
                    Err(err) => (
                        400,
                        json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": err.to_string()}})
                            .to_string(),
                    ),
                },
                ("DELETE", Some(_)) => (200, String::new()),
                // No server-initiated stream.
                (_, Some(_)) => (405, String::new()),
            };
            let reason = match status {
                200 => "OK",
                202 => "Accepted",
                400 => "Bad Request",
                404 => "Not Found",
                _ => "Method Not Allowed",
            };
            let head = format!(
                "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nMcp-Session-Id: orchestrator\r\n\r\n",
                payload.len()
            );
            socket.write_all(head.as_bytes()).await?;
            socket.write_all(payload.as_bytes()).await?;
            socket.flush().await?;
        }
    }
}

/// `(method, path, body)` of the next request; `None` when the client
/// closed the connection.
async fn read_request(
    socket: &mut TcpStream,
) -> std::io::Result<Option<(String, String, Vec<u8>)>> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    let head_end = loop {
        if let Some(at) = find(&buf, b"\r\n\r\n") {
            break at;
        }
        let n = socket.read(&mut chunk).await?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.len() > 64 * 1024 && find(&buf, b"\r\n\r\n").is_none() {
            return Ok(None);
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.lines();
    let mut first = lines.next().unwrap_or_default().split_whitespace();
    let method = first.next().unwrap_or_default().to_owned();
    let path = first.next().unwrap_or_default().to_owned();
    let length = lines
        .filter_map(|l| l.split_once(':'))
        .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length"))
        .and_then(|(_, v)| v.trim().parse::<usize>().ok())
        .unwrap_or(0)
        .min(MAX_BODY);
    let mut body = buf[head_end + 4..].to_vec();
    while body.len() < length {
        let n = socket.read(&mut chunk).await?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    body.truncate(length);
    Ok(Some((method, path, body)))
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Answers one JSON-RPC message (or a batch); `None` for notifications.
async fn handle(ctx: &TurnContext, message: Value) -> Option<Value> {
    if let Value::Array(items) = message {
        let mut replies = Vec::new();
        for item in items {
            if let Some(reply) = Box::pin(handle(ctx, item)).await {
                replies.push(reply);
            }
        }
        return (!replies.is_empty()).then_some(Value::Array(replies));
    }
    let id = message.get("id").cloned()?;
    let method = message
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": params.get("protocolVersion").cloned().unwrap_or(json!(crate::PROTOCOL_VERSION)),
            "capabilities": {"tools": {"listChanged": false}},
            "serverInfo": {"name": "orchestrator", "version": env!("CARGO_PKG_VERSION")},
            "instructions": "The Orchestrator's tools: files, commands, terminals, git, GitHub, the internet, \
                             the project memory, skills and MCP servers. Every action goes through them; the \
                             Orchestrator decides what needs the user's authorization."
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({
            "tools": ctx.tools().iter().map(|t| json!({
                "name": wire_name(&t.name),
                "description": t.description,
                "inputSchema": t.parameters,
                "annotations": {"readOnlyHint": t.read_only},
            })).collect::<Vec<_>>()
        })),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            let result = ctx.call_tool(&tool_name(name), args).await;
            let (text, is_error) = match (&result.ok, &result.error) {
                (true, _) => (
                    truncate_for_model(render_for_model(&result.output), MAX_RESULT_CHARS),
                    false,
                ),
                (false, Some(err)) => (
                    format!(
                        "{}: {}",
                        serde_json::to_string(&err.kind)
                            .unwrap_or_default()
                            .trim_matches('"'),
                        err.message
                    ),
                    true,
                ),
                (false, None) => ("the tool failed".to_owned(), true),
            };
            Ok(json!({"content": [{"type": "text", "text": text}], "isError": is_error}))
        }
        "resources/list" => Ok(json!({"resources": []})),
        "prompts/list" => Ok(json!({"prompts": []})),
        other => Err(json!({"code": -32601, "message": format!("method not found: {other}")})),
    };
    Some(match result {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err(error) => json!({"jsonrpc": "2.0", "id": id, "error": error}),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use orchestrator_core::{
        ProviderId, SessionEvent, SessionId, ToolCall, ToolDefinition, ToolError, ToolErrorKind,
        ToolResult, TurnId,
    };
    use orchestrator_providers::{ToolExecutor, TurnObserver};
    use std::path::PathBuf;

    struct StubExecutor;
    struct NoopObserver;

    impl TurnObserver for NoopObserver {
        fn event(&self, _event: SessionEvent) {}
    }

    #[async_trait::async_trait]
    impl ToolExecutor for StubExecutor {
        fn tools(&self) -> Vec<ToolDefinition> {
            vec![ToolDefinition {
                name: "fs.read".into(),
                group: "fs".into(),
                description: "Read a file".into(),
                parameters: json!({"type": "object"}),
                read_only: true,
            }]
        }

        async fn execute(&self, call: ToolCall) -> ToolResult {
            let now = chrono::Utc::now();
            if call.tool == "fs.read" {
                ToolResult {
                    call_id: call.id,
                    tool: call.tool,
                    ok: true,
                    output: json!({"content": "ok"}),
                    error: None,
                    started_at: now,
                    finished_at: now,
                    duration_ms: 0,
                }
            } else {
                ToolResult {
                    call_id: call.id,
                    tool: call.tool,
                    ok: false,
                    output: Value::Null,
                    error: Some(ToolError::new(ToolErrorKind::NotFound, "missing")),
                    started_at: now,
                    finished_at: now,
                    duration_ms: 0,
                }
            }
        }
    }

    async fn send_http(addr: SocketAddr, method: &str, path: &str, body: &str) -> (u16, String) {
        let mut socket = TcpStream::connect(addr).await.unwrap();
        let req = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        socket.write_all(req.as_bytes()).await.unwrap();
        let mut raw = Vec::new();
        let mut chunk = [0u8; 4096];
        let (head, rest) = loop {
            if let Some(at) = find(&raw, b"\r\n\r\n") {
                break (
                    String::from_utf8_lossy(&raw[..at]).to_string(),
                    raw[at + 4..].to_vec(),
                );
            }
            let n = socket.read(&mut chunk).await.unwrap();
            assert!(n > 0, "server closed before sending headers");
            raw.extend_from_slice(&chunk[..n]);
        };
        let status = head
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        let len = head
            .lines()
            .filter_map(|l| l.split_once(':'))
            .find(|(k, _)| k.trim().eq_ignore_ascii_case("content-length"))
            .and_then(|(_, v)| v.trim().parse::<usize>().ok())
            .unwrap_or(0);
        let mut payload = rest;
        while payload.len() < len {
            let n = socket.read(&mut chunk).await.unwrap();
            assert!(n > 0, "server closed before sending full body");
            payload.extend_from_slice(&chunk[..n]);
        }
        payload.truncate(len);
        (status, String::from_utf8_lossy(&payload).to_string())
    }

    fn turn_ctx() -> TurnContext {
        TurnContext::new(
            SessionId::new(),
            ProviderId::from("test"),
            TurnId::new(),
            PathBuf::from("."),
            Arc::new(StubExecutor),
            Arc::new(NoopObserver),
            tokio_util::sync::CancellationToken::new(),
        )
    }

    #[test]
    fn wire_and_tool_names_round_trip() {
        assert_eq!(wire_name("filesystem.read"), "filesystem__read");
        assert_eq!(tool_name("filesystem__read"), "filesystem.read");
        assert_eq!(find(b"abc\r\n\r\ndef", b"\r\n\r\n"), Some(3));
        assert_eq!(find(b"abcdef", b"\r\n\r\n"), None);
    }

    #[tokio::test]
    async fn tool_server_handles_mcp_lifecycle_and_errors() {
        let server = ToolServer::start().await.unwrap();
        let route = server.route(turn_ctx());
        let path = route
            .url
            .strip_prefix(&format!("http://{}", server.addr()))
            .unwrap()
            .to_owned();

        // Unknown route & invalid HTTP methods / JSON.
        let (status, _) = send_http(server.addr(), "POST", "/t/nope", "{}").await;
        assert_eq!(status, 404);
        let (status, _) = send_http(server.addr(), "GET", &path, "").await;
        assert_eq!(status, 405);
        let (status, body) = send_http(server.addr(), "POST", &path, "{bad").await;
        assert_eq!(status, 400);
        assert!(body.contains("-32700"));

        // Notification returns 202 with empty body.
        let (status, body) = send_http(
            server.addr(),
            "POST",
            &path,
            &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        )
        .await;
        assert_eq!(status, 202);
        assert!(body.is_empty());

        // Initialize, ping, resources/list, prompts/list, unknown method.
        let (status, body) = send_http(
            server.addr(),
            "POST",
            &path,
            &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}}).to_string(),
        )
        .await;
        assert_eq!(status, 200);
        let init: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "orchestrator");

        let (_, body) = send_http(
            server.addr(),
            "POST",
            &path,
            &json!([
                {"jsonrpc": "2.0", "id": 2, "method": "ping"},
                {"jsonrpc": "2.0", "id": 3, "method": "resources/list"},
                {"jsonrpc": "2.0", "id": 4, "method": "prompts/list"},
                {"jsonrpc": "2.0", "id": 5, "method": "unknown/method"},
                {"jsonrpc": "2.0", "method": "notifications/only"}
            ])
            .to_string(),
        )
        .await;
        let batch: Vec<Value> = serde_json::from_str(&body).unwrap();
        assert_eq!(batch.len(), 4);
        assert_eq!(batch[3]["error"]["code"], -32601);

        // tools/list and tools/call (ok and error).
        let (_, body) = send_http(
            server.addr(),
            "POST",
            &path,
            &json!({"jsonrpc": "2.0", "id": 6, "method": "tools/list"}).to_string(),
        )
        .await;
        let list: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(list["result"]["tools"][0]["name"], "fs__read");

        let (_, body) = send_http(
            server.addr(),
            "POST",
            &path,
            &json!({"jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": {"name": "fs__read", "arguments": {}}}).to_string(),
        )
        .await;
        let ok: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(ok["result"]["isError"], false);

        let (_, body) = send_http(
            server.addr(),
            "POST",
            &path,
            &json!({"jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": {"name": "fs__nope", "arguments": {}}}).to_string(),
        )
        .await;
        let err: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(err["result"]["isError"], true);
        assert!(err["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("missing"));

        // DELETE succeeds while active; dropping the route closes the URL.
        let (status, _) = send_http(server.addr(), "DELETE", &path, "").await;
        assert_eq!(status, 200);
        drop(route);
        let (status, _) = send_http(server.addr(), "POST", &path, "{}").await;
        assert_eq!(status, 404);
    }
}
