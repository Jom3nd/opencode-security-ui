# Pendências — Aba TERMINAL (OpenCode)

Branch atual: `feat/terminal-opencode`
Plano: `docs/superpowers/plans/2026-12-22-terminal-opencode.md`
Design: `docs/superpowers/specs/2026-12-22-terminal-opencode-design.md`

## Concluído

- [x] Design e plano commitados (`40a2e06`).
- [x] Task 1: validações de diretório/modelo, `opencode_args`, `origin_allowed`, `default_directory` e testes passando (`f68afeb`).

## Em andamento (não commitado)

- [ ] Task 2: `crates/server/src/terminal.rs` já contém sessão PTY, resolução de shell/OpenCode, `parse_start_message` e novos testes, mas ainda **não foi compilado/testado nem commitado**.

## Falta concluir

- [ ] Task 2: rodar `cargo test -p opencode-security-server terminal::tests -v`, corrigir erros e:
  - criar `crates/server/src/http/terminal.rs` (`GET /api/terminal/info` e `GET /api/terminal/ws` same-origin);
  - registrar rotas em `crates/server/src/http/mod.rs`;
  - adicionar `ws://127.0.0.1:*` em `connect-src` no `src-tauri/tauri.conf.json`;
  - commitar como `feat(terminal): sessao pty e websocket same-origin`.
- [ ] Task 3: vendorizar `xterm.js` 5.5 + `addon-fit` 0.10 em `web/vendor/`, criar `terminal_bridge.js`, atualizar `web/index.html` e `web/styles/terminal.css`; validar com `trunk build`; commitar.
- [ ] Task 4: rota `Route::Terminal` (`/terminal`), `api::terminal_info()`, wrapper `web/src/terminal_bridge.rs`, página `web/src/pages/terminal.rs` (diretório, seletor de modelo, `INICIAR OPENCODE`, `SHELL`, `PARAR`, `LIMPAR`) e integração da aba ao lado de `HISTÓRICO` em `web/src/app.rs`; testar/compilar; commitar.
- [ ] Task 5: validação final (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `trunk build --release` em `web/`), smoke test do WebSocket/PTY (incluindo rejeição de Origin inválida e encerramento do processo ao fechar socket), rebuild do instalador com `.\scripts\build_installer.ps1 -SkipChecks`, commit e push.

## Observações

- `PENDENCIAS.md` é local e não deve ser commitado.
- Lembrar de prefixar comandos PowerShell com: `$env:PATH += ";$env:USERPROFILE\.cargo\bin"`.
- Preservar textos, IDs, classes, animações e funcionalidades existentes.
