# Terminal OpenCode — Design

Data: 2026-12-22
Status: aprovado (abordagem A)

## 1. Intenção

Adicionar uma aba `TERMINAL` ao lado de `HISTÓRICO` para que a pessoa use um terminal real
dentro do aplicativo, escolha o diretório de trabalho, selecione um modelo do OpenCode e
inicie o OpenCode (`opencode mini --model ...`) sem digitar comandos manualmente.

## 2. Objetivos

- Aba `TERMINAL` em `/terminal`, entre `HISTÓRICO` e o restante da navegação.
- Terminal interativo real via PTY no backend Rust e `xterm.js` no frontend.
- Barra de controle com diretório, seletor de modelo, `INICIAR OPENCODE`, `SHELL`,
  `PARAR` e `LIMPAR`.
- `INICIAR OPENCODE` executa `opencode mini --model <provider/model>` no diretório
  escolhido; sem modelo selecionado, omite `--model` e usa o padrão do OpenCode.
- Modelos carregados do catálogo já existente (`/api/catalog/models`) e compartilhados
  com o modelo padrão de `╱ CONFIG`.
- Diretório padrão retornado pelo backend e seleção via `POST /api/fs/list`.
- Ao abrir a aba, inicia automaticamente um shell no diretório padrão.

## 3. Não objetivos

- Não transformar o terminal em um chat/LLM próprio nem chamar APIs de modelo diretamente.
- Não expor terminal fora de loopback nem aceitar conexões WebSocket de outra origem.
- Não persistir histórico de comandos/saídas em disco.
- Não alterar o fluxo existente de `/api/runs`, histórico ou relatórios.

## 4. Abordagens consideradas

1. **Terminal real + iniciar OpenCode (escolhida)** — PTY no servidor Axum + WebSocket
   same-origin + `xterm.js` vendorizado. Permite comandos livres e `opencode mini` interativo
   com seleção de modelo. Custo: processo PTY e assets JS adicionais.
2. **Executor de mensagens (`opencode run`)** — mais simples, mas não interativo.
3. **Apenas launcher do servidor** — menor escopo, mas não atende terminal de verdade.

## 5. Arquitetura

### Backend

- `crates/server/src/terminal.rs`: validação de diretório/modelo, origem WebSocket,
  construção de comandos, criação de PTY por `portable-pty` e sessão com cleanup.
- `crates/server/src/http/terminal.rs`: `GET /api/terminal/info` e
  `GET /api/terminal/ws` (upgrade WebSocket).
- Protocolo WebSocket:
  - primeira mensagem texto JSON:
    `{"type":"start","mode":"shell"|"opencode","directory":"...","model":"...","cols":120,"rows":30}`
  - cliente → servidor: `{"type":"input","data":"..."}`, `{"type":"resize","cols":N,"rows":N}`
  - servidor → cliente: frames binários com saída do PTY; texto JSON
    `{"type":"started","mode":"..."}` e `{"type":"error","message":"..."}`
  - fechar o WebSocket encerra o processo/sessão PTY.
- Segurança: servidor continua em loopback; upgrade só aceita `Origin` ausente ou igual ao
  `Host`; diretório deve ser absoluto e existente; modelo aceita apenas caracteres seguros
  e é passado como argumento separado (sem interpolação de shell).
- Windows: shell `pwsh.exe`/`powershell.exe`; execução do OpenCode resolve
  `OPENCODE_BIN`, `opencode.exe` no `PATH` ou `opencode.cmd` via `cmd /C`.
- Linux/macOS: shell `$SHELL`/`/bin/sh`; OpenCode direto do `PATH`.
- OpenCode é iniciado com `mini` e opcionalmente `--model <id>`; o backend não usa shell
  para montar esses argumentos no caso de binário direto.

### Frontend

- `web/vendor/`: `xterm.js`, `xterm.css`, `addon-fit.js` e `terminal_bridge.js`
  vendorizados, copiados pelo Trunk para `dist/vendor/`.
- `web/vendor/terminal_bridge.js` expõe `window.OscTerminal` com
  `mount(hostId, onStatusJson)`, `start(optionsJson)`, `stop()`, `clear()`, `focus()`,
  `dispose()`. Ele controla `Terminal`, `FitAddon`, `ResizeObserver`, WebSocket e o
  callback de status JSON.
- `web/src/pages/terminal.rs`: página da aba, barra de controle, seletor de diretório,
  seletor de modelo, status e ciclo de vida do bridge.
- `web/src/state.rs`: rota `Route::Terminal` para `/terminal`.
- `web/src/api.rs`: `terminal_info()` para `GET /api/terminal/info`.
- `web/styles/terminal.css`: estilos do painel/terminal usando a paleta atual.
- `src-tauri/tauri.conf.json`: CSP `connect-src` inclui `ws://127.0.0.1:*`.
- Tema do xterm alinhado ao visual preto/verde-fósforo existente.

## 6. Critérios de sucesso

- `cargo fmt`, `clippy`, `cargo test --workspace` e `trunk build --release` passam.
- Aba `TERMINAL` aparece ao lado de `HISTÓRICO` e abre em `/terminal`.
- Shell interativo responde a comandos no diretório selecionado.
- `INICIAR OPENCODE` inicia `opencode mini` com o modelo selecionado no catálogo.
- Fechar a aba/app encerra o processo PTY; origem cruzada e modelo/diretório inválidos
  são rejeitados.
