import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { ApprovalView } from "../lib/types";
import { ApprovalBar } from "./ApprovalBar";

const request: ApprovalView = {
  id: "req-1",
  callId: "call-1",
  tool: "shell.exec",
  summary: "rm -rf dist",
  detail: null,
  reason: "comando destrutivo exige confirmação",
  mode: "assisted",
  rule: null,
  command: "rm -rf dist",
  sessionId: "sess-1",
  agentId: null,
  agentTitle: null,
  taskId: null,
  projectId: null,
  projectName: null,
  provider: "openai",
  requestedAt: "2026-10-19T12:00:00Z",
};

describe("ApprovalBar", () => {
  it("renders nothing when there are no pending approvals", () => {
    const html = renderToStaticMarkup(
      <ApprovalBar pending={[]} onAnswer={async () => {}} onOpen={() => {}} />,
    );
    expect(html).toBe("");
  });

  it("renders the oldest request with actions and count for multiple pending items", () => {
    const single = renderToStaticMarkup(
      <ApprovalBar pending={[request]} onAnswer={async () => {}} onOpen={() => {}} />,
    );
    expect(single).toContain('role="alert"');
    expect(single).toContain("rm -rf dist");
    expect(single).toContain("comando destrutivo exige confirmação");
    expect(single).toContain("Permitir");
    expect(single).toContain("Nesta sessão");
    expect(single).toContain("Negar");
    expect(single).toContain("Detalhes");

    const multiple = renderToStaticMarkup(
      <ApprovalBar
        pending={[request, { ...request, id: "req-2" }]}
        onAnswer={async () => {}}
        onOpen={() => {}}
      />,
    );
    expect(multiple).toContain("Ver todos (2)");
  });
});
