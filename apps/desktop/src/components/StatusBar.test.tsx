import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { formatUsd } from "../lib/format";
import type { AppInfo, BudgetView } from "../lib/types";
import { StatusBar } from "./StatusBar";

const baseInfo: AppInfo = {
  version: "0.2.0",
  os: "linux",
  arch: "x86_64",
  baseDir: "/home/dev/proj",
  dataDir: "/tmp/orchestrator",
  database: "/tmp/orchestrator.db",
  databaseWarning: null,
  defaultShell: "bash",
  dataNotices: [],
};

const baseProps = {
  ready: true,
  info: baseInfo,
  workspace: "/home/dev/proj",
  branch: "main",
  spentToday: null,
  onOpenCost: () => {},
  update: null,
  onOpenAbout: () => {},
  onOpenData: () => {},
};

describe("StatusBar", () => {
  it("renders connected runtime state, branch, workspace and version", () => {
    const html = renderToStaticMarkup(<StatusBar {...baseProps} />);
    expect(html).toContain("Runtime conectado");
    expect(html).toContain("main");
    expect(html).toContain("/home/dev/proj");
    expect(html).toContain("shell: bash");
    expect(html).toContain("linux/x86_64");
    expect(html).toContain("v0.2.0");
  });

  it("shows unavailable state, update chip, database warning and spend summary", () => {
    const spent: BudgetView = {
      spentTodayUsd: 1.25,
      budgetUsd: 5.0,
      exhausted: false,
      unpriced: 1,
    };
    const html = renderToStaticMarkup(
      <StatusBar
        {...baseProps}
        ready={false}
        info={{ ...baseInfo, databaseWarning: "sem permissão" }}
        spentToday={spent}
        update="Atualização 0.2.1"
        working={[
          { sessionId: "s1", title: "Sessão 1", label: "lendo arquivo", since: Date.now() },
          { sessionId: "s2", title: "Sessão 2", label: "rodando testes", since: Date.now() },
        ]}
      />,
    );
    expect(html).toContain("Runtime indisponível");
    expect(html).toContain("2 IAs trabalhando");
    expect(html).toContain(`hoje: ${formatUsd(1.25)} de ${formatUsd(5.0)} +?`);
    expect(html).toContain("Atualização 0.2.1");
    expect(html).toContain("Banco indisponível: nada será guardado ao fechar");
  });
});
