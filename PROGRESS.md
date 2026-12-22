# Checkpoint de progresso — OpenCode Security UI

Data: 2026-12-18
Status: trabalho em andamento (working tree não commitado)

## Onde está o projeto

- Raiz: `C:\Users\jgmcsantos\Desktop\opencode-security-ui`
- Spec: `docs/superpowers/specs/2026-12-18-opencode-security-ui-design.md`
- Plano: `docs/superpowers/plans/2026-12-18-opencode-security-ui.md`
- Snapshot OpenAPI real v2.5.1 baixado em `docs/contracts/opencode-v2.5.1.openapi.json` (~1,1 MB).

## Ferramentas

- Toolchain Rust 1.88.0 GNU (`wasm32-unknown-unknown` instalado), Trunk 0.21.14.
- `dlltool.exe` real do MSYS2 + DLLs em `C:\Users\jgmcsantos\.cargo\bin` (destravou build GNU no Windows).
- `.cargo/config.toml` antigo (bypass inválido) foi removido; não recriar.
- Prefixar comandos shell com: `$env:PATH += ";$env:USERPROFILE\.cargo\bin"`.

## Concluído

### `crates/shared`
- Contratos completos (`Operation`, `Effort`, `PatchSelection`, `ValidationError`,
  `CommandSpec`, `CreateRunRequest::command_spec`, `RunState`, `RunRecord`,
  `RunFilter`, `ArtifactKind`, `ServerEvent`, `ArtifactSet`).
- 13 testes passando anteriormente: `cargo test -p opencode-security-shared`.

### `crates/server` (compila: `cargo check -p opencode-security-server` = OK)
- `opencode.rs`: cliente reescrito conforme OpenAPI v2.5.1:
  - trata `204`/corpo vazio como `null`;
  - `create_session` envia `{"location":{"directory":...},"title":...,"metadata":...}`
    e lê `data.id`;
  - `list_commands_at` com `location[directory]`;
  - `connect_key`, `get_session`, `interrupt`, forms/permissions replies;
  - erros redigem `Authorization: Bearer`, `api_key=`, `OPENCODE_TOKEN=`, campos JSON
    `key`, e a própria chave em falha de `connect_key`.
- `artifacts.rs`: confinamento canônico ao diretório do relatório, allowlist de nomes,
  patch apenas `F<n>`, stamp `review-stamp.json` ou `OPENCODE-SECURITY-REVISION-*.json`,
  snapshot/diff de diretórios `OPENCODE-SECURITY-*`, escolha corroborada por mensagens.
- `report.rs`: Markdown com HTML bruto tratado como texto + Ammonia (`http/https/mailto`),
  `parse_jsonl_findings`, `count_severities`.
- `runs.rs`: validação de path absoluto, checagem de comando no catálogo, criação de
  sessão, despacho de comando (falha persistida como `failed`), monitor em background
  (poll de sessão/mensagens/forms/permissions), estados reais, descoberta de artefatos
  por operação, cancelamento por ID do run, `sync_run` sob demanda.
- `http/mod.rs`: todas as rotas internas §7.2 com sintaxe Axum 0.8 (`{id}`),
  encaminhamento validado de forms/permissions (decisão apenas `once|always|reject`),
  leitura de artefatos (Markdown também como HTML sanitizado via `?format=html`,
  download via `?download=1`), catálogo, `fs/list`, SSE `/api/events`,
  fallback SPA (assets ausentes/dotfiles => 404) e limite de corpo 64 KiB.
- `config.rs`: loopback obrigatório para `OPENCODE_URL`; bind fora de loopback agora
  exige `OPENCODE_ALLOW_NON_LOOPBACK=1`; `redact_secret` não vaza prefixo.
- `lib.rs`: exporta `artifacts` e `report`.
- Ainda **sem testes de integração** com mock.

### `web` (compila: `cargo check -p opencode-security-web --target wasm32-unknown-unknown` = OK, 0 warnings; `cargo test -p opencode-security-web --lib` = 13/13 OK)
- `components/nc/`: callbacks migrados de `.call(...)` para `.run(...)` (Leptos 0.8),
  `Dialog`/`Sheet`/`Drawer`/`DropdownMenu` adaptados para `ChildrenFn` + `#[prop(optional, into)] open`,
  `Tabs`/`Tab`/`TabPanel` atualizados com `active` e `ChildrenFn`.
- Componentes próprios implementados e exportados em `web/src/components/mod.rs`:
  `settings.rs`, `terminal_log.rs`, `run_timeline.rs`, `dynamic_form.rs`,
  `permission_dialog.rs`, `findings_table.rs`, `patch_list.rs`, `report_view.rs`,
  `history_table.rs`.
- `api.rs`: adicionados `catalog_commands(directory)` e `get_report_html(run_id)`;
  corrigido `RequestInit` (`set_method`, `set_headers`, `set_body`).
- `view_model.rs`: parsers e helpers puros testáveis (mensagens/tokens/custo,
  findings JSONL, stamp verified/unverified, patches `UNTESTED`, entradas `fs/list`,
  diretório pai Windows/POSIX, formulários/permissões pendentes, timeline e
  detecção de comandos ausentes).
- `main.rs` e `app.rs`: shell completo com navegação por pathname, `popstate`,
  carga inicial de conexão/catálogo, preferências visuais (scanlines/reduced motion),
  gatilho diagonal `╱ CONFIG` e `SettingsSheet`.
- `pages/console.rs`: 5 cards de operação, formulário dinâmico, directory picker
  (`POST /api/fs/list`), aviso de rede obrigatório para Dependencies/Refresh,
  seleção de relatório para patches, pré-requisitos e alerta offline.
- `pages/run.rs`: timeline observada, terminal com auto-scroll/pausa, tokens/custo
  reais, `INTERROMPER` com confirmação, diálogos de forms/permissions (`always` com
  segunda confirmação), SSE + ressincronização.
- `pages/history.rs`: busca, filtros de operação/estado, paginação por cursor,
  skeletons e estado vazio.
- `pages/report.rs`: banner verified/unverified do stamp, metadados, abas
  (Relatório/Findings/Patches), Markdown sanitizado, downloads e modal read-only
  de diff de patch (`UNTESTED`).
- `index.html`, `Trunk.toml` e `styles/terminal.css` atualizados para o build Trunk
  e estilização completa dos novos componentes.

## Pendente (próximos passos)

1. Instalar/disponibilizar `trunk` no `PATH` e executar `trunk build` / `trunk build --release` em `web`.
2. Servidor: testes de integração com mock OpenCode fiel ao snapshot v2.5.1
   (sessão/command/SSE/reconexão/forms/permissions/relatórios/patch/refresh),
   redação, traversal e allowlist.
3. Verificação final obrigatória:
   - `cargo fmt --all -- --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace`
   - `trunk build --release`
   - `cargo build -p opencode-security-server --release`
4. `README.md`, `.env.example`, `.gitignore` (dist, target, .env, histórico local).

## Observações

- Nenhum commit foi feito; `git status` mostra alterações em quase todos os arquivos e
  novos: `Cargo.lock`, `crates/server/src/lib.rs`, `web/src/components/nc/`,
  `docs/contracts/opencode-v2.5.1.openapi.json` (modificado).
- Alguns arquivos antigos tinham caracteres corrompidos; os reescritos estão em UTF-8.
- Nenhum scan real foi executado; o fluxo será validado com mock local.
