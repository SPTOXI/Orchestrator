import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { ContextBar } from "./ContextBar";

describe("ContextBar", () => {
  it("renders default empty chips when no project or provider is active", () => {
    const html = renderToStaticMarkup(
      <ContextBar
        projectName={null}
        branch={null}
        gitStatus={null}
        terminals={[]}
        processes={[]}
        providerName={null}
        providerCount={0}
        runningSessions={0}
        task={null}
        openTasks={0}
        agent={null}
        agentSummary="—"
        autonomy={{ value: "Assistido", hint: "Pede confirmação", warn: false }}
        onOpenAutonomy={() => {}}
      />,
    );
    expect(html).toContain("Orchestrator");
    expect(html).toContain("Assistido");
    expect(html).toContain("0 abertos · 0 processos");
  });

  it("renders project, active provider, task, agent, branch deltas and warning autonomy chip", () => {
    const html = renderToStaticMarkup(
      <ContextBar
        projectName="Orchestrator"
        branch="main"
        gitStatus={{
          root: "/repo",
          branch: "main",
          upstream: "origin/main",
          ahead: 2,
          behind: 1,
          clean: false,
          files: [{ path: "a.ts", index: "M", worktree: " " }],
          stash: 0,
          remotes: [],
        } as unknown as Parameters<typeof ContextBar>[0]["gitStatus"]}
        terminals={[{ id: "t1", alive: true } as Parameters<typeof ContextBar>[0]["terminals"][number]]}
        processes={[{ id: "p1", status: "running" } as Parameters<typeof ContextBar>[0]["processes"][number]]}
        providerName="Claude"
        providerCount={2}
        runningSessions={1}
        task={{ title: "Corrigir CI", status: "IN_PROGRESS" }}
        openTasks={3}
        agent={{ title: "Agente 1", status: "RUNNING" }}
        agentSummary="1 rodando"
        autonomy={{ value: "Autônomo (1 pedido)", hint: "Aguardando você", warn: true }}
        onOpenAutonomy={() => {}}
      />,
    );
    expect(html).toContain("/ Orchestrator");
    expect(html).toContain("Claude · 1 sessão ativa");
    expect(html).toContain("Corrigir CI");
    expect(html).toContain("Agente 1");
    expect(html).toContain("Autônomo (1 pedido)");
    expect(html).toContain("chip warn clickable");
    expect(html).toContain("main ↑2 ↓1 · 1 alteração");
    expect(html).toContain("1 aberto · 1 processo");
  });
});
