# Terminal OpenCode Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Adicionar a aba TERMINAL ao lado de HISTÓRICO com terminal PTY interativo, seleção de diretório/modelo e botão para iniciar `opencode mini` com o modelo escolhido.

**Architecture:** Backend Axum adiciona `terminal.rs` (portable-pty) e rotas `/api/terminal/info` + `/api/terminal/ws` same-origin. Frontend Leptos adiciona rota `/terminal`, página com toolbar e `xterm.js` vendorizado via bridge JS que fala WebSocket com o backend.

**Tech Stack:** Rust 1.88, Axum 0.8 (feature `ws`), tokio, portable-pty 0.8, futures-util, Leptos 0.8 CSR/WASM, xterm.js + addon-fit vendorizados, Tauri v2 CSP.

**Spec:** `docs/superpowers/specs/2026-12-22-terminal-opencode-design.md`

## Global Constraints

- Servidor continua vinculado apenas a loopback por padrão; nenhuma rota fora de loopback.
- WebSocket só aceita `Origin` ausente ou igual ao `Host`.
- Diretório deve ser absoluto e existente; modelo deve casar `^[A-Za-z0-9][A-Za-z0-9._:/@#+-]{0,199}$`.
- OpenCode: `opencode mini` com `--model <id>` opcional; sem interpolação de shell.
- Preservar todos os textos/IDs/classes existentes, animações e funcionalidades atuais.
- Não persistir chaves, comandos ou saída do terminal.
- Verificações finais obrigatórias: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release`.

## Review Focus

- WebSocket de outra origem ou com `Host` ausente não deve abrir PTY.
- Modelo com espaços/metacaracteres ou começando com `-` deve ser rejeitado antes de montar args.
- Diretório relativo/inexistente deve retornar erro JSON no WebSocket e não criar sessão.
- Fechar o WebSocket, trocar de sessão ou sair da página deve encerrar o processo PTY filho.
- Se `opencode` não estiver no PATH, `INICIAR OPENCODE` deve mostrar erro no terminal/status sem derrubar o app.

---

### Task 1: Validações e comandos puros do terminal

**Files:**
- Create: `crates/server/src/terminal.rs`
- Modify: `crates/server/src/lib.rs` (adicionar `pub mod terminal;`)
- Modify: `crates/server/Cargo.toml` (adicionar `portable-pty = "0.8"`, `futures-util = "0.3"`, `axum` feature `ws`, tokio feature `sync`)

**Interfaces:**
- Consumes: nada.
- Produces:
  - `pub fn validate_directory(path: &str) -> Result<std::path::PathBuf, String>`
  - `pub fn validate_model(model: &str) -> Result<(), String>`
  - `pub fn opencode_args(model: Option<&str>) -> Vec<String>`
  - `pub fn origin_allowed(origin: Option<&str>, host: Option<&str>) -> bool`
  - `pub fn default_directory() -> std::path::PathBuf`

- [ ] **Step 1: Escrever testes falhando em `crates/server/src/terminal.rs`**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opencode_args_with_and_without_model() {
        assert_eq!(opencode_args(None), vec!["mini"]);
        assert_eq!(
            opencode_args(Some("opencode/deepseek-v4.1-flash-free")),
            vec!["mini", "--model", "opencode/deepseek-v4.1-flash-free"]
        );
    }

    #[test]
    fn model_validation_accepts_catalog_ids_and_rejects_injection() {
        for ok in [
            "opencode/deepseek-v4.1-flash-free",
            "ollama/qwen3:4b",
            "provider/model#variant",
            "provider/model@1",
        ] {
            assert!(validate_model(ok).is_ok(), "{ok} deveria ser aceito");
        }
        for bad in ["", "-evil", "a b", "a;b", "a\nb", "a/b --flag"] {
            assert!(validate_model(bad).is_err(), "{bad} deveria ser rejeitado");
        }
    }

    #[test]
    fn directory_validation_requires_absolute_existing_directory() {
        let existing = default_directory();
        assert!(validate_directory(&existing.to_string_lossy()).is_ok());
        assert!(validate_directory("relative/path").is_err());
        assert!(validate_directory(&format!(
            "{}{}__does_not_exist__",
            std::env::temp_dir().display(),
            std::path::MAIN_SEPARATOR
        ))
        .is_err());
    }

    #[test]
    fn origin_must_be_absent_or_match_host() {
        assert!(origin_allowed(None, Some("127.0.0.1:8080")));
        assert!(origin_allowed(Some("http://127.0.0.1:8080"), Some("127.0.0.1:8080")));
        assert!(origin_allowed(Some("http://localhost:7000"), Some("localhost:7000")));
        assert!(!origin_allowed(Some("http://evil.example"), Some("127.0.0.1:8080")));
        assert!(!origin_allowed(Some("http://127.0.0.1:9999"), Some("127.0.0.1:8080")));
        assert!(!origin_allowed(Some("http://127.0.0.1:8080"), None));
    }
}
```

- [ ] **Step 2: Rodar teste para ver falhar**

Run: `cargo test -p opencode-security-server terminal::tests -v`
Expected: FAIL por funções não definidas.

- [ ] **Step 3: Implementar as funções em `crates/server/src/terminal.rs`**

`validate_directory` rejeita vazio/relativo/não-diretório; `validate_model` aplica regex manual
(sem crate nova): primeiro char ASCII alfanumérico, restantes `[A-Za-z0-9._:/@#+-]`, len 1..=200;
`opencode_args` retorna `["mini"]` ou `["mini", "--model", model]`; `origin_allowed` compara
`Url::parse(origin).host_str()+port` com `host` (case-insensitive), aceitando `origin == None`;
`default_directory` usa `HOME`/`USERPROFILE` se existir como diretório, senão `current_dir()`,
senão `temp_dir()`. Adicionar `pub mod terminal;` em `crates/server/src/lib.rs`.

- [ ] **Step 4: Rodar teste para ver passar**

Run: `cargo test -p opencode-security-server terminal::tests -v`
Expected: PASS (4 testes).

- [ ] **Step 5: Commit**

```bash
git add crates/server/Cargo.toml crates/server/src/lib.rs crates/server/src/terminal.rs
git commit -m "feat(terminal): validacoes e comandos do terminal"
```

---

### Task 2: Sessão PTY, WebSocket e endpoints

**Files:**
- Modify: `crates/server/src/terminal.rs` (sessão PTY, shell/opencode command resolution)
- Create: `crates/server/src/http/terminal.rs`
- Modify: `crates/server/src/http/mod.rs` (registrar rotas e módulo)
- Modify: `src-tauri/tauri.conf.json` (CSP `connect-src` com `ws://127.0.0.1:*`)

**Interfaces:**
- Consumes: `validate_directory`, `validate_model`, `opencode_args`, `origin_allowed`, `default_directory`.
- Produces:
  - `pub struct TerminalSession` com `pub fn write(&mut self, bytes: &[u8]) -> Result<(), String>`,
    `pub fn resize(&mut self, cols: usize, rows: usize) -> Result<(), String>`,
    `pub fn reader(&mut self) -> Box<dyn std::io::Read + Send>`,
    `pub fn kill(&mut self)`
  - `pub fn spawn_shell(cwd: &std::path::Path, cols: usize, rows: usize) -> Result<TerminalSession, String>`
  - `pub fn spawn_opencode(cwd: &std::path::Path, model: Option<&str>, cols: usize, rows: usize) -> Result<TerminalSession, String>`
  - `pub fn opencode_available() -> bool`
  - Rotas: `GET /api/terminal/info` → `{"shell":"...","default_directory":"...","opencode_available":bool}`;
    `GET /api/terminal/ws` upgrade WebSocket.

- [ ] **Step 1: Implementar resolução de shell/OpenCode e PTY em `terminal.rs`**

- `shell_spec()`: Windows tenta `pwsh.exe` no PATH, senão `powershell.exe` com `["-NoLogo"]`;
  Unix usa `SHELL`/`/bin/sh`.
- `resolve_opencode()`: respeita `OPENCODE_BIN`; no Windows procura `opencode.exe` no PATH,
  senão `opencode.cmd` e executa via `cmd.exe /C`; Unix procura `opencode` no PATH.
  Retornar `Option<(String, Vec<String>)>` para prefixo + args.
- `spawn_pty(program, args, cwd, cols, rows)`: `portable_pty::native_pty_system().openpty`,
  `CommandBuilder` com cwd e env `TERM=xterm-256color`, `COLORTERM=truecolor`,
  `take_writer`, `try_clone_reader`, `spawn_command`; guardar master/child.
- `TerminalSession::kill` chama `child.kill()` e derruba recursos; `Drop` também chama kill.
- `opencode_available()` true se `resolve_opencode().is_some()`.

- [ ] **Step 2: Implementar `crates/server/src/http/terminal.rs`**

`info` responde JSON com `shell` (nome do shell), `default_directory` e `opencode_available`.
`ws(upgrade, headers)`: valida `origin_allowed(headers["origin"], headers["host"])`; se inválido
retorna `403`. Caso contrário `upgrade.max_message_size(256*1024).on_upgrade(handle_socket)`.

`handle_socket(socket)`:
- espera primeira mensagem texto JSON `Start { r#type, mode, directory, model, cols, rows }`
  (`#[serde(rename = "type")]`), `mode` `shell|opencode`, `cols/rows` limitados a `10..=500`;
- valida `validate_directory`; se `opencode`, valida `model` opcional e chama `spawn_opencode`,
  senão `spawn_shell`; erro envia `{"type":"error","message":...}` e fecha;
- envia `{"type":"started","mode":...}`;
- `let (mut sink, mut stream) = socket.split();`
- thread leitora do PTY envia chunks `Vec<u8>` por `tokio::sync::mpsc::unbounded_channel`;
- `tokio::select!` entre mensagens client (`input` escreve no PTY; `resize` chama `resize`;
  binário/fechado encerra) e chunks do PTY (envia `Message::Binary(bytes.into())`);
- no fim chama `session.kill()` e fecha.

- [ ] **Step 3: Registrar no router e CSP**

Em `crates/server/src/http/mod.rs`: `pub mod terminal;` (ou `mod terminal;`) e rotas
`.route("/api/terminal/info", get(terminal::info))` e `.route("/api/terminal/ws", get(terminal::ws))`.
Em `src-tauri/tauri.conf.json` adicionar `ws://127.0.0.1:*` no final de `connect-src`.

- [ ] **Step 4: Rodar testes/compilação do servidor**

Run: `cargo test -p opencode-security-server -v`
Expected: PASS todos os testes (incluindo 4 de terminal).

- [ ] **Step 5: Commit**

```bash
git add crates/server/src/terminal.rs crates/server/src/http/terminal.rs crates/server/src/http/mod.rs src-tauri/tauri.conf.json
git commit -m "feat(terminal): sessao pty e websocket same-origin"
```

---

### Task 3: Assets xterm.js e bridge JS

**Files:**
- Create: `web/vendor/xterm.js`, `web/vendor/xterm.css`, `web/vendor/addon-fit.js`
- Create: `web/vendor/terminal_bridge.js`
- Modify: `web/index.html` (copiar `vendor` e carregar assets)
- Modify: `web/styles/terminal.css` (estilos do terminal)

**Interfaces:**
- Produces `window.OscTerminal`:
  - `mount(hostId: string, onStatusJson: (json: string) => void): void`
  - `start(optionsJson: string): void` (`{mode,directory,model,cols,rows}`)
  - `stop()`, `clear()`, `focus()`, `dispose()`.

- [ ] **Step 1: Vendorizar xterm.js v5 + addon-fit**

Baixar `xterm.js`, `xterm.css` de `@xterm/xterm@5.5.0` e `addon-fit.js` de
`@xterm/addon-fit@0.10.0` para `web/vendor/` (UMD: globais `Terminal` e `FitAddon.FitAddon`).

- [ ] **Step 2: Criar `web/vendor/terminal_bridge.js`**

Implementar estado único (`term`, `fitAddon`, `ws`, `statusCb`, `mode`):
- `mount`: cria `new Terminal({ cursorBlink: true, fontFamily: "'JetBrains Mono', 'Cascadia Code', Consolas, monospace", fontSize: 13, theme: { background: "#030806", foreground: "#5af78e", cursor: "#5af78e", selectionBackground: "#1f5f3a" } })`, carrega `FitAddon`, `term.open(el)`, `fit.fit()`, `ResizeObserver` refaz fit e envia `{type:"resize"}` se WS aberto, `term.onData` envia `{type:"input", data}` se WS aberto.
- `start`: fecha ws anterior, abre `ws(s)://location.host/api/terminal/ws`, `binaryType="arraybuffer"`; no open envia `{type:"start", ...JSON.parse(options)}`; `onmessage`: `string` → JSON `started/error` atualiza status via `statusCb(JSON.stringify(...))` e escreve erro no terminal; `ArrayBuffer`/`Blob` → `term.write(new Uint8Array(...))`; `onclose` → status `stopped`.
- `stop`: fecha ws e atualiza status `stopped`; `clear`: `term.clear()`; `focus`: `term.focus()`; `dispose`: `stop`, desconecta ResizeObserver, `term.dispose()`.
- status JSON: `{"state":"starting|running|stopped|error","mode":"shell|opencode","message":"..."}`.

- [ ] **Step 3: Incluir assets no `web/index.html` e estilos**

Adicionar em `<head>`:
```html
<link data-trunk rel="copy-dir" href="vendor" />
<link rel="stylesheet" href="/vendor/xterm.css" />
<script src="/vendor/xterm.js"></script>
<script src="/vendor/addon-fit.js"></script>
<script src="/vendor/terminal_bridge.js"></script>
```
Adicionar em `web/styles/terminal.css`:
```css
.terminal-card { display: flex; flex-direction: column; gap: 1rem; }
.terminal-toolbar { display: grid; grid-template-columns: minmax(240px, 1fr) minmax(220px, 320px); gap: 0.75rem; align-items: end; }
.terminal-actions { grid-column: 1 / -1; display: flex; flex-wrap: wrap; gap: 0.5rem; }
.terminal-host { height: min(58vh, 520px); min-height: 300px; border: 1px solid var(--panel-border); background: #030806; padding: 0.45rem; overflow: hidden; }
.terminal-host .xterm, .terminal-host .xterm-viewport { height: 100%; }
.terminal-status { font-size: 0.75rem; letter-spacing: 0.08em; text-transform: uppercase; }
.terminal-status.running { color: var(--primary); }
.terminal-status.error { color: var(--danger); }
.terminal-status.stopped { color: var(--text-muted); }
@media (max-width: 720px) { .terminal-toolbar { grid-template-columns: 1fr; } }
```

- [ ] **Step 4: Verificar cópia no build**

Run: `trunk build` em `web/`
Expected: sucesso e arquivos `web/dist/vendor/xterm.js`, `xterm.css`, `addon-fit.js`, `terminal_bridge.js`.

- [ ] **Step 5: Commit**

```bash
git add web/vendor web/index.html web/styles/terminal.css
git commit -m "feat(terminal): vendorizar xterm e bridge websocket"
```

---

### Task 4: Rota, aba e página TERMINAL

**Files:**
- Modify: `web/Cargo.toml` (adicionar `js-sys = "0.3"`)
- Modify: `web/src/state.rs` (`Route::Terminal`, parse `/terminal`, teste)
- Modify: `web/src/api.rs` (`terminal_info()`)
- Create: `web/src/terminal_bridge.rs` (wrapper `OscTerminal`)
- Create: `web/src/pages/terminal.rs`
- Modify: `web/src/pages/mod.rs`, `web/src/lib.rs`, `web/src/app.rs` (rota, módulo, aba e render)

**Interfaces:**
- Consumes: `window.OscTerminal`, `GET /api/terminal/info`, `POST /api/fs/list`, `state.catalog.models`, sinal de contexto `selected_model`, `Dialog`, `Input`, `Select`, `Button`, `Alert`.
- Produces: rota `Route::Terminal`, componente `TerminalPage`, funções `terminal_bridge::mount/start/stop/clear/focus/dispose`.

- [ ] **Step 1: Atualizar rota com teste**

Em `web/src/state.rs` adicionar `Terminal` ao enum `Route`; em `parse_route`, `if path == "/terminal" { return Route::Terminal; }`;
adicionar assert `assert_eq!(parse_route("/terminal"), Route::Terminal);`.
Rodar: `cargo test -p opencode-security-web --lib route_parsing -v`
Expected: compilar e passar.

- [ ] **Step 2: Adicionar `api::terminal_info()`**

```rust
pub async fn terminal_info() -> Result<Value, String> {
    get_json("/api/terminal/info").await
}
```

- [ ] **Step 3: Criar `web/src/terminal_bridge.rs`**

Wrapper wasm para `window.OscTerminal` usando `js_sys::Reflect`:
```rust
pub fn mount(host_id: &str, on_status: &wasm_bindgen::closure::Closure<dyn FnMut(String)>) -> Result<(), String>;
pub fn start(options: &serde_json::Value) -> Result<(), String>;
pub fn stop();
pub fn clear();
pub fn focus();
pub fn dispose();
```
`call(method, args: &[JsValue])` localiza `window.OscTerminal`, obtém função via `Reflect::get` e chama `Function::call1/call2`; converte exceções JS em `Err(String)`.

- [ ] **Step 4: Criar `web/src/pages/terminal.rs`**

Sinais: `directory` (inicial vindo de `terminal_info.default_directory`), `status` (`stopped|starting|running|error`), `status_msg`, `picker_open`, `picker_path`, `picker_entries`, `picker_loading`, `picker_error`, `error`.
- `Effect` inicial: chama `api::terminal_info()`, define `directory`, `shell_label` e então `terminal_bridge::mount("terminal-host", &status_closure)` e auto-inicia `start_session("shell")`; se info falhar, status `error`.
- Closure de status guardada em `Rc<Closure<...>>` com `forget`; ao receber JSON atualiza `status`/`status_msg`/`error`.
- `start_session(mode)`: valida diretório não vazio; monta `options = {"mode": mode, "directory": directory, "model": if mode=="opencode" { selected_model } else "", "cols": 0, "rows": 0}` (bridge substitui 0 por `term.cols/rows`); chama `terminal_bridge::start`; atualiza status `starting`.
- Toolbar:
  - título `TERMINAL` + badge de status (`PARADO`/`INICIANDO`/`SHELL ATIVO`/`OPENCODE ATIVO`/`ERRO`).
  - Diretório: `Input` + botão `PROCURAR` abre `Dialog` com lista de `parse_fs_entries`, `IR`, `ACIMA`, `SELECIONAR ESTA PASTA` (mesmo padrão do Console).
  - Modelo: `Select` com `<option value="">"Padrão do OpenCode"</option>` e opções de `state.catalog.models` (`m.id` → `m.name`), ligado ao sinal de contexto `selected_model`.
  - Botões: `INICIAR OPENCODE` (`start_session("opencode")`), `SHELL` (`start_session("shell")`), `PARAR` (`terminal_bridge::stop()`), `LIMPAR` (`terminal_bridge::clear()`).
  - `<div id="terminal-host" class="terminal-host"></div>`.
- `on_cleanup`: `terminal_bridge::dispose()`.
- Erros de `start`/bridge exibidos em `Alert`.

- [ ] **Step 5: Exportar e integrar em `app.rs`**

Em `pages/mod.rs`: `pub mod terminal; pub use terminal::TerminalPage;`.
Em `lib.rs` adicionar `pub mod terminal_bridge;` (ou conforme módulos existentes).
Em `app.rs`: importar `TerminalPage`; adicionar botão de nav `TERMINAL` depois de `HISTÓRICO` com rota `/terminal` e classe ativa para `Route::Terminal`; no match adicionar `Route::Terminal => view! { <TerminalPage /> }.into_any()`.

- [ ] **Step 6: Rodar testes do web e build**

Run: `cargo test -p opencode-security-web --lib -v` e `trunk build --release` em `web/`.
Expected: PASS e build release OK.

- [ ] **Step 7: Commit**

```bash
git add web/Cargo.toml web/src/state.rs web/src/api.rs web/src/terminal_bridge.rs web/src/pages/terminal.rs web/src/pages/mod.rs web/src/lib.rs web/src/app.rs
git commit -m "feat(terminal): aba e pagina de terminal com iniciar opencode"
```

---

### Task 5: Verificação final, smoke test e instalador

**Files:**
- Modify: `docs/superpowers/plans/2026-12-22-terminal-opencode.md` (marcar checkboxes)
- Optional: `README.md` (seção curta sobre aba TERMINAL)
- Build output: `target/release/bundle/nsis/OpenCode Security UI_0.1.0_x64-setup.exe`

**Interfaces:**
- Consumes: tudo das tasks 1–4.
- Produces: validação completa e instalador atualizado.

- [ ] **Step 1: Rodar validações completas**

Run:
```powershell
$env:PATH += ";$env:USERPROFILE\.cargo\bin"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd web; trunk build --release; cd ..
```
Expected: todos passam sem warnings/erros.

- [ ] **Step 2: Smoke test do WebSocket/PTY**

Subir servidor local (`cargo run -p opencode-security-server` com `OPENCODE_SECURITY_DIST=web/dist` se necessário)
e validar com PowerShell `ClientWebSocket` em `ws://127.0.0.1:5174/api/terminal/ws`:
- enviar `{"type":"start","mode":"shell","directory":"C:\\...","cols":80,"rows":24}`;
- receber `{"type":"started","mode":"shell"}` e saída binária ao enviar `{"type":"input","data":"echo terminal-ok`r"}`;
- origem inválida (`Origin: http://evil.example`) retorna HTTP 403;
- fechar socket e confirmar que o processo filho não fica órfão.

- [ ] **Step 3: Rebuild do instalador Tauri**

Run: `.\scripts\build_installer.ps1 -SkipChecks`
Expected: `OpenCode Security UI_0.1.0_x64-setup.exe` atualizado em `target/release/bundle/nsis/`.

- [ ] **Step 4: Commit final e push**

```bash
git add -A
git commit -m "chore(terminal): validacao final e instalador atualizado"
git push
```
