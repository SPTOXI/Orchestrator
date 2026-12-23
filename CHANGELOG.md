# Changelog

Todas as mudanças relevantes do **Orchestrator** são registradas aqui.
O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o
versionamento segue o [SemVer](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Segurança e dependências
- Atualizado `vite` para `8.3.3` (#22).
- Atualizado `rustls` para `0.23.46` (#23).

### Governança, CI e testes
- Adicionados `LICENSE` (MIT), `CHANGELOG.md`, `SECURITY.md` e `CONTRIBUTING.md`.
- Tabela de estado do `README.md` atualizada para refletir as ADRs 0024–0026 e os releases publicados.
- CI ampliado para validar o app desktop também em Windows e macOS (além de Linux).
- Ampliados os testes de `packages/mcp` e `packages/providers/cli`, e adicionados lint e testes de componentes no frontend.

## [0.2.0] — 2026-10-19

### Alterado (economia de tokens — [ADR-0026](./docs/adr/0026-economia-de-tokens-nas-ferramentas-e-nos-pedidos.md))
- Resultados de ferramentas enviados aos modelos em menos tokens (#12).
- Ferramentas filtradas por sessão e composição enxuta do prompt (#13).
- Ajuste do tamanho dos resultados de ferramentas à conexão e limpeza de resultados antigos antes de compactar (#14).
- Tabelas compactas para listas, saídas menores em pedidos auxiliares e Claude Code sem skills desnecessárias (#15).
- Schemas de ferramentas mais enxutos para os modelos (#16), incluindo ferramentas de servidores MCP conectados (#19).
- Regras ignoram arquivos já lidos pela própria CLI ou duplicados em outro arquivo (#18).

### Dependências
- Atualizado `source-map-js` (#6).

## [0.1.5] — 2026-10-07

### Corrigido
- Modelos locais: a conexão passa a aparecer sem reiniciar, com o nome correto, e o teste mostra o andamento (#11).

## [0.1.4] — 2026-10-06

### Corrigido
- Modelos locais: suporte aos nomes do formato novo de modelos e uso de ferramentas pelo prompt quando o modelo não suporta chamadas nativas (#10).

## [0.1.3] — 2026-10-06

### Corrigido
- Motor local: instalação busca o release mais novo que contém o pacote da plataforma, e erros ficam visíveis na tela (#8).

## [0.1.2] — 2026-10-06

### Alterado
- Motor local próprio baseado em `llama.cpp`, removendo a dependência de Ollama ([ADR-0025](./docs/adr/0025-motor-local-proprio.md), #7).

## [0.1.1] — 2026-10-06

### Adicionado
- Conselho de IAs que analisa em conjunto e executa com reserva entre os membros ([ADR-0024](./docs/adr/0024-conselho-que-analisa-junto.md)).

### Registrado
- Pendência para cadastro das chaves de assinatura da atualização automática (#4).

## [0.1.0] — 2026-10-05

### Adicionado
- Entrega inicial completa das **Fases 0–12**:
  - Runtime desktop Tauri 2 + React + TypeScript + Rust com filesystem, shell, terminal PTY, gerenciador de processos e observabilidade (`HISTORY`).
  - Detecção de projeto (`PROJECT PROFILE`) e integração com Git local.
  - Camada de providers (`AIProvider`), sessões e cadastro livre de APIs com cofre do SO.
  - Roteador de modelos e Conselho de IAs.
  - SQLite embutido com memória L1/L2/L3, histórico, decisões, Context Builder e Handoff entre IAs.
  - Task Manager, agentes/subagentes, travas de arquivo e modos de autonomia (`Assistido`, `Autônomo`, `Acesso Irrestrito` e `Pause`).
  - Integração com GitHub (PRs, issues, CI e merge).
  - Contabilização de tokens/custo real, cache de prompt, compactação de contexto, retentativas e supervisão de processos.
  - Instaladores para Windows, macOS e Linux, workflow de release e estrutura de atualização automática assinada.
- Acesso total da IA com `web.fetch`, `http.request` e segredos por marcador `{{secret:NOME}}` ([ADR-0020](./docs/adr/0020-acesso-total-da-ia.md)).
- Configurações, regras, skills, servidores MCP, assinaturas por CLI e modelos offline ([ADR-0021](./docs/adr/0021-configuracoes-assinaturas-offline-e-mcp.md)).
- Preservação de dados nas atualizações com backups automáticos e restauração ([ADR-0022](./docs/adr/0022-dados-preservados-nas-atualizacoes.md)).
- Múltiplos projetos abertos e projetos relacionados cujas IAs se consultam ([ADR-0023](./docs/adr/0023-varios-projetos-e-projetos-relacionados.md)).

### Registrado
- Pendência para assinatura de código no Windows via SignPath Foundation (#3).
