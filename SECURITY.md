# Política de Segurança

A segurança é crítica no **Orchestrator**, pois o aplicativo executa comandos
locais, manipula arquivos do workspace e gerencia chaves de API e tokens.

## Versões suportadas

| Versão | Suporte |
| ------ | ------- |
| `0.2.x` | ✅ Recebe correções de segurança |
| `< 0.2.0` | ❌ Atualize para a versão mais recente |

## Como reportar uma vulnerabilidade

**Não abra uma issue pública** para falhas de segurança.

Use um dos canais privados abaixo:

1. **GitHub Security Advisories** (preferencial): na aba **Security** do
   repositório `SPTOXI/Orchestrator`, clique em **Report a vulnerability**.
2. Ao reportar, inclua:
   - versão do Orchestrator e sistema operacional;
   - passos para reproduzir ou prova de conceito;
   - impacto esperado (ex.: vazamento de segredo, bypass de autonomia, execução indevida).

Respondemos o mais rápido possível e, após confirmar e corrigir o problema,
publicamos uma nova versão com crédito ao pesquisador (se desejado).

## Arquitetura de segurança relevante

- **Segredos no cofre do sistema:** chaves de API, tokens do GitHub e segredos
  das ferramentas ficam no Windows Credential Manager, macOS Keychain ou Linux
  Secret Service (`vault.rs`), nunca em arquivos de texto ou no banco SQLite.
- **Marcadores `{{secret:NOME}}`:** valores de segredos usados por ferramentas
  são mascarados (`***`) nas saídas e no histórico.
- **Gate de autonomia (ADR-0016):** operações destrutivas, remotas ou fora do
  projeto passam pelas regras de autonomia configuradas pelo usuário (`Assistido`,
  `Autônomo` ou `Acesso Irrestrito`).
- **Atualizações assinadas:** o plugin updater do Tauri só é ativado quando a
  chave pública é embutida no build e valida a assinatura `minisign` antes de
  instalar (ADR-0019).
- **Aplicativo local:** o app desktop (Tauri) não expõe servidor HTTP público
  para a rede.

## Limitações conhecidas de distribuição

- **Assinatura de código no Windows:** ainda pendente (issue #3).
- **Chaves de atualização automática:** ainda pendente de cadastro nos segredos
  do repositório (issue #4).
