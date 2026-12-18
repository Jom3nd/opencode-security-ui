# OpenCode Security UI

Central visual para operar o [`alirion-io/opencode-security`](https://github.com/alirion-io/opencode-security) sem digitar comandos slash.

## O que é

Uma aplicação local (Leptos/WASM + backend Axum) que:

- executa as cinco operações públicas do `opencode-security` por formulários;
- acompanha sessões OpenCode em tempo real via eventos/SSE;
- mantém histórico local (somente metadados) e abre relatórios Markdown, JSONL e SARIF;
- exibe patches sugeridos como artefatos para revisão — nunca os aplica;
- oferece aba de configurações (gatilho diagonal inferior esquerdo) para conexão, chaves de integração e modelo.

## Estética

Terminal clandestino: fundo preto profundo, verde-fósforo, tipografia monoespaçada, conteúdo centralizado, scanlines discretas e contraste WCAG AA.

## Modelo de confiança

- Nada é aplicado, commitado ou enviado automaticamente.
- Chaves de provedor são encaminhadas ao OpenCode e nunca salvas por esta aplicação.
- A interface roda em loopback e aceita apenas URLs OpenCode em `localhost`/`127.0.0.1`/`::1`.
- Analisar código não confiável exige sandbox externa; esta UI não é sandbox.

## Pré-requisitos

- Rust 1.88+ com alvo `wasm32-unknown-unknown`
- Trunk (`cargo install trunk`)
- OpenCode `v2.5.1` (ou compatível) instalado e acessível
- Python 3.9+ no `PATH`
- O skill `opencode-security` instalado no repositório que será analisado
- Opcional: `osv-scanner` para varredura de dependências offline

## Desenvolvimento

```bash
# 1. Instale dependências de frontend (uma vez)
cargo install trunk
cargo install nocomponents-cli

# 2. Inicialize componentes nocomponents (já feito neste repo)
cd web
cargo nocli init --trunk
cargo nocli components add button card input ... # veja docs/superpowers/plans

# 3. Rode em desenvolvimento
cargo run -p opencode-security-server   # backend em http://127.0.0.1:5174
trunk serve                             # frontend em http://127.0.0.1:5173
```

## Build de produção

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
trunk build --release
cargo build -p opencode-security-server --release
```

## Licença

MIT. Inclui componentes do `notreallyuri/nocomponents` (Apache-2.0) preservando os avisos de licença exigidos.
