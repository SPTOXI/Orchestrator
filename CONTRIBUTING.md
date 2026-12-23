# Como contribuir

Obrigado pelo interesse em contribuir com o **Orchestrator**!

## Princípios do projeto

Antes de propor mudanças, leia a seção 1 do [`ARCHITECTURE.md`](./ARCHITECTURE.md).
Os princípios mais importantes no dia a dia:

- Nenhum módulo do núcleo depende de um provider específico — tudo passa por `AIProvider`.
- Providers apenas pedem `tool_call`; quem executa é o **Tool Runtime**.
- Logs, histórico e auditoria são sempre registrados.
- Segredos ficam exclusivamente no cofre do sistema (`vault.rs`), nunca em código, logs ou banco.
- Operações destrutivas ou remotas passam pelo gate de autonomia ([ADR-0016](./docs/adr/0016-autonomia-e-pause.md)).

## Pré-requisitos

- **Node.js** ≥ 20 (testado com 22)
- **pnpm** ≥ 9 (testado com 10)
- **Rust** ≥ 1.90 via `rustup`
- **Git** ≥ 2.30
- Dependências de sistema do Tauri (no Linux: `libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`)

## Fluxo de desenvolvimento

```bash
pnpm install          # instala dependências do workspace pnpm
pnpm dev              # abre o app desktop em modo desenvolvimento
```

### Decisões arquiteturais (ADRs)

Toda mudança estrutural, ou que adicione algo fora do `ARCHITECTURE.md`, deve
ser registrada em [`docs/adr/`](./docs/adr) **antes** da implementação
(formato: *Contexto → Decisão → Consequências*) e incluída em
[`docs/adr/README.md`](./docs/adr/README.md).

### Antes de abrir um Pull Request

Execute as mesmas verificações cobradas pela CI:

```bash
pnpm version:check    # garante versão única em todos os arquivos
pnpm check            # typecheck + lint frontend + cargo fmt --check + cargo clippy -D warnings
pnpm test             # testes Rust, testes da interface e testes de scripts
```

### Convenções de testes

- **Rust:** testes de integração em `packages/*/tests/` e unitários em módulos `#[cfg(test)]`.
- **Frontend:** testes de utilitários e componentes ao lado do código (`*.test.ts` / `*.test.tsx`).
- Evite `.unwrap()` em código de produção (prefira propagação de erro com `?` ou tratamento explícito).

### Convenção de commits

Use mensagens claras em português seguindo o histórico do repositório:

- `Fase N: <resumo>` para trabalho de fase.
- `<Área>: <resumo>` para demais mudanças (ex.: `Runtime: …`, `CI: …`, `Docs: …`, `Testes: …`).

## Segurança

Para reportar vulnerabilidades, consulte [`SECURITY.md`](./SECURITY.md).
Não abra issues públicas para falhas de segurança.
