# OpenCode Security UI — Design

Data: 2026-12-18
Status: aguardando aprovação do documento

## 1. Intenção

Criar uma central visual para operar o `alirion-io/opencode-security` sem que a pessoa precise digitar seus comandos slash. O produto é destinado a revisões defensivas de repositórios que a usuária está autorizada a analisar.

A interface deve parecer um terminal clandestino elegante, não uma dashboard SaaS genérica: preto profundo, verde-fósforo, tipografia monoespaçada, conteúdo centralizado, bordas finas, brilho contido e scanlines discretas. A estética não deve comprometer legibilidade, acessibilidade nem a percepção clara de risco e permissões.

## 2. Objetivos

- Executar as cinco operações públicas do `opencode-security` por formulários visuais.
- Usar a API HTTP V2 real do OpenCode, sem inventar endpoints no repositório de segurança.
- Exibir andamento por eventos, mensagens e ferramentas da sessão.
- Apresentar formulários de escopo/custo e pedidos de permissão durante a execução.
- Manter histórico pesquisável de execuções e abrir os relatórios Markdown, JSONL e SARIF.
- Permitir configurar conexão, provedor, modelo e chaves pela aba diagonal inferior esquerda.
- Usar componentes e primitives do `notreallyuri/nocomponents` em Leptos 0.8 CSR.
- Preservar o modelo de confiança do `opencode-security`: nada de aplicar patches, commits, pushes ou permissões silenciosas.

## 3. Não objetivos

- Não criar funcionalidades de invasão, exploração ou ataque.
- Não oferecer um shell arbitrário nem um campo para executar comandos OpenCode livres.
- Não aplicar patches, alterar o repositório analisado ou executar testes dos patches pela UI.
- Não substituir o pipeline multiagente nem recalcular seus vereditos por LLM.
- Não criar um serviço multiusuário exposto à internet, autenticação de contas ou nuvem.
- Não adicionar SSR/hidratação; o `nocomponents` é adotado no modo CSR suportado.
- Não instalar automaticamente OpenCode, Python, `osv-scanner` ou o skill de segurança.

## 4. Anti-objetivos

O resultado falha mesmo compilando se:

- mostrar progresso percentual, fases ou sucesso inventados;
- esconder um estado `unverified`, uma cobertura parcial ou uma falha;
- salvar chaves em `localStorage`, SQLite, logs ou respostas de configuração;
- liberar `always` automaticamente ou contornar perguntas de permissão;
- enviar código ao OSV ou iniciar refresh/dependências sem os avisos do fluxo original;
- transformar a estética em excesso de animação, glow ou ruído visual;
- depender de React ou substituir os componentes pedidos por outra biblioteca de UI.

## 5. Restrições e fatos dos projetos integrados

### opencode-security

O repositório contém agentes, skill, comandos e um núcleo Python; não expõe um servidor HTTP. Os comandos públicos são:

| Operação na UI | Comando OpenCode | Argumentos |
| --- | --- | --- |
| Repositório | `opencode-security-scan` | área opcional |
| Mudanças | `opencode-security-changes` | ref/base/SHA opcional |
| Dependências | `opencode-security-deps` | sem argumentos pela UI |
| Patches | `opencode-security-patch` | `all`, `high` ou IDs como `F1,F3` |
| Threat intel | `opencode-security-refresh` | sem argumentos |

Cada análise produz, quando concluída, um diretório `OPENCODE-SECURITY-<timestamp>/` com relatório Markdown, JSONL, SARIF e stamp de revisão. Patches são artefatos não testados e somente revisáveis. O status de verificação e a severidade vêm dos artefatos calculados pelo núcleo; a UI apenas os apresenta.

### nocomponents

A biblioteca usa Rust 1.88+, Leptos 0.8 e Tailwind no modo CSR. A camada estilizada deve ser copiada para o código do aplicativo com `cargo nocli`, pois Tailwind precisa enxergar os arquivos. O app usará essa camada instalada como código próprio, preservando os avisos de licença necessários.

Componentes previstos: `button`, `card`, `input`, `textarea`, `label`, `select`, `native-select`, `radio-group`, `tabs`, `table`, `data-table`, `badge`, `dialog`, `alert-dialog`, `sheet`, `drawer`, `scroll-area`, `progress`, `skeleton`, `spinner`, `toast`, `tooltip`, `separator`, `empty`, `alert`, `dropdown-menu` e `code`. O conjunto final pode ser reduzido, mas não trocado por outra biblioteca.

### OpenCode V2

**Compatibilidade da primeira versão (decisão do projetista):** o alvo testado é OpenCode `v2.5.1`, disponível no ambiente, com `opencode-security` no commit `86c6691697ded6c6500df83ea21569dfa175a964`. Os fixtures e o cliente seguirão um snapshot do OpenAPI dessa versão, versionado no projeto. Outras versões podem funcionar por compatibilidade, mas não serão anunciadas como suportadas sem testes; mudanças incompatíveis de schema produzem erro explícito, não uma camada de compatibilidade especulativa.

A fonte da integração é `https://opencode.ai/docs/openapi.json`. Os endpoints principais são:

- conexão e catálogo: `GET /api/info`, `GET /api/command`, `GET /api/integration`, `GET /api/provider`, `GET /api/model`;
- credenciais: `POST /api/integration/{integrationID}/connect/key`;
- sessões: `POST /api/session`, `GET/PATCH /api/session/{sessionID}`, `GET /api/session`;
- execução: `POST /api/session/{sessionID}/command`, `POST /api/session/{sessionID}/interrupt`;
- acompanhamento: `GET /api/event`, `GET /api/session/{sessionID}/message`;
- interação: rotas de `form` e `permission` da sessão, incluindo suas respostas;
- artefatos: `GET /api/fs/list`, `GET /api/fs/find`, `GET /api/fs/read/*`.

A API de eventos é live-only e não faz replay. Portanto, reconexões exigem ressincronização por sessão, mensagens, formulários e permissões. A rota `GET /api/credential` não será usada porque ela inclui valores secretos.

## 6. Abordagens consideradas

### 6.1 Aplicação web local com backend Rust — escolhida

Leptos/WASM no navegador e um backend Axum local que serve os assets, conversa com o OpenCode e mantém o índice de histórico.

Vantagens: segue o stack do `nocomponents`, mantém tokens fora do navegador, permite uma API interna restrita e facilita leitura de artefatos. Custo: há dois processos conceituais e um passo de build WASM/Rust.

### 6.2 Aplicativo desktop Tauri

Reutilizaria a UI Leptos num WebView e daria uma experiência instalável. Não foi escolhido nesta etapa porque empacotamento, assinatura e integração nativa aumentam o escopo sem mudar as operações pedidas. A separação UI/backend não impede um empacotamento Tauri futuro.

### 6.3 CSR puro direto na API OpenCode

Reduziria processos, mas depende de CORS, expõe credenciais de conexão ao navegador e torna histórico/artefatos mais frágeis. Foi rejeitada para um aplicativo com chaves e acesso a repositórios.

## 7. Arquitetura escolhida

### 7.1 Workspace

Um workspace Rust com:

- `web`: Leptos 0.8 CSR, roteamento, estado visual, componentes `nocomponents` copiados e Tailwind;
- `server`: Axum, cliente HTTP OpenCode, SSE, persistência de histórico e serving dos assets compilados;
- `shared`: tipos serializáveis das operações, execuções, filtros e respostas internas.

Desenvolvimento usa Trunk para o frontend e o servidor Axum; produção usa o Axum para servir o bundle gerado. Um launcher pode ser adicionado depois, mas “sem CLI” significa que nenhuma operação de segurança exige digitar comandos.

### 7.2 Backend como fachada restrita

O backend não será um proxy HTTP genérico. Ele terá rotas internas com allowlist de operações e validação de tipos, impedindo comandos arbitrários, leitura irrestrita e acesso a endpoints de credenciais.

Rotas internas planejadas:

- `GET /api/health` e `GET /api/connection`;
- `GET /api/catalog/integrations|providers|models|commands`;
- `POST /api/catalog/integrations/:id/key`;
- `POST /api/fs/list`;
- `GET /api/runs` e `POST /api/runs`;
- `GET /api/runs/:id`, `GET /api/runs/:id/messages`;
- `POST /api/runs/:id/cancel`;
- `GET /api/runs/:id/forms` e `POST /api/runs/:id/forms/:formID/reply`;
- `GET /api/runs/:id/permissions` e `POST /api/runs/:id/permissions/:requestID/reply`;
- `GET /api/runs/:id/report/:kind`, com `kind` restrito a Markdown, JSONL, SARIF, stamp ou patch conhecido;
- `GET /api/events`, um SSE same-origin alimentado pelo event stream upstream.

**Topologia da primeira versão (decisão do projetista):** OpenCode, Axum, navegador e repositórios analisados ficam na mesma máquina. `OPENCODE_URL` aceita apenas endereços loopback (`localhost`, `127.0.0.1` ou `::1`), com token opcional em `OPENCODE_TOKEN`; servidores remotos não são suportados nesta entrega. Assim, todos os paths e artefatos pertencem ao mesmo filesystem e nenhuma chave atravessa a rede externa. O token nunca vai ao WASM. Chaves de provedores são enviadas somente pela rota same-origin de configuração, em loopback, encaminhadas ao endpoint de integração e descartadas; não são persistidas nem registradas. Suporte remoto futuro exigiria TLS, autenticação e outro modelo de paths, e não deve ser simulado pela configuração atual.

### 7.3 Ciclo de uma execução

1. A pessoa escolhe a operação, o diretório e os argumentos permitidos.
2. O backend valida path absoluto, operação e argumentos; verifica conexão e presença do comando necessário.
3. Cria uma sessão OpenCode no diretório do repositório, com título e metadata `source=opencode-security-ui`, `runID`, operação e esforço. Uma sessão pertence a uma única execução.
4. Persiste o registro local e envia o comando correspondente por `session.command`.
5. Eventos atualizam o estado. Não existe progresso inventado: o spinner é indeterminado e as fases exibidas derivam de eventos/mensagens reais.
6. Formulários e permissões pendentes aparecem em diálogos. A pessoa pode responder, autorizar `once`/`always` ou rejeitar. `always` exige confirmação adicional e nunca é default.
7. Ao concluir, o backend aplica a regra de artefatos da operação, associa os produtos ao histórico e lê os dados disponíveis.
8. Falha de descoberta de artefatos não apaga nem invalida a sessão; a UI informa o resultado da execução e a indisponibilidade separadamente.

### 7.4 Contrato de artefatos por operação

- **Repositório, mudanças e dependências:** esperam um novo diretório `OPENCODE-SECURITY-<timestamp>/` com `OPENCODE-SECURITY-RESULTS.md`, `.jsonl`, `.sarif` e stamp de revisão. A associação considera o repositório, o horário de início e o caminho confirmado nas mensagens; não escolhe cegamente o diretório mais recente. Se o diretório esperado não for localizado, o run usa `report_missing`.
- **Patches:** não criam um relatório-base novo. A UI exige a seleção de um relatório existente e envia seu diretório junto da seleção (`all`, `high` ou IDs), evitando o fallback implícito para o relatório mais recente. Os produtos esperados ficam em `<PROD>/patches/`: `PATCHES.md`, `patches.jsonl`, `F<n>.patch` e `F<n>.md`. Um preflight `stale`, uma recusa ou um lote sem patch escrito são resultados possíveis, não `report_missing`; a tela mostra a mensagem da sessão e o relatório de origem. Se a sessão indicar artefatos que não puderem ser lidos, a disponibilidade fica marcada como erro separado.
- **Threat intel:** atualiza o pacote instalado e não gera relatório nem diretório de produtos. Sucesso é o resultado real da sessão/comando; o histórico mostra a mensagem `old -> new` quando fornecida e nunca abre uma tela de relatório vazia.

### 7.5 Estados de execução

`draft` existe apenas no formulário. O histórico usa:

- `connecting`: criando sessão ou aguardando envio;
- `awaiting_input`: formulário, confirmação de custo ou permissão pendente;
- `running`: sessão ativa sem pendência conhecida;
- `succeeded`: execução OpenCode concluída com sucesso;
- `failed`: erro de execução, comando ou transporte;
- `interrupted`: cancelamento confirmado;
- `report_missing`: somente para repositório/mudanças/dependências que terminaram sem o relatório-base esperado.

O status de execução é separado do status de verificação do relatório (`verified`/`unverified`) e da disponibilidade de artefatos. Um scan pode terminar com sucesso e ainda ter verificação não confirmada; isso deve estar explícito.

### 7.6 Histórico

SQLite local, por `rusqlite`, guarda apenas metadados: ID interno, session ID, path do repositório, operação, argumentos não secretos, esforço, timestamps, estado, report path opcional, erro redigido e contadores extraídos dos artefatos.

Não guarda chaves, tokens, corpo integral de logs ou código analisado. O histórico faz reconcile com o OpenCode e o filesystem ao abrir a aplicação. Registros podem ser filtrados por texto, operação e estado, com paginação por cursor. Excluir um item do histórico não apaga a sessão nem os relatórios; uma ação separada de arquivar sessão pode ser oferecida com confirmação.

## 8. Experiência e telas

### 8.1 Casca visual

- Canvas máximo de aproximadamente 1180 px, centralizado, com margens generosas.
- Fundo `#050705`, painéis próximos de `#090D0A`, texto verde-claro e verde primário luminoso.
- Vermelho/âmbar reservados a severidade, erro e ações destrutivas; não competem com o verde de sistema.
- Fonte local em cascata: `Cascadia Code`, `JetBrains Mono`, `Consolas`, monospace; sem fonte remota obrigatória.
- Grid e scanlines em pseudo-elementos, sutilmente; respeitam `prefers-reduced-motion` e podem ser desligados.
- Ícones Lucide já adotados pelo `nocomponents`; sem emojis como ícones de controle.

Header: marca `OPENCODE // SECURITY`, estado da conexão e navegação `CONSOLE` / `HISTÓRICO`.

Configurações: botão fixo no canto inferior esquerdo, rotacionado alguns graus na diagonal, com label `╱ CONFIG`. Abre um `Sheet` lateral. No mobile, o botão permanece acessível sem sobrepor ações primárias.

### 8.2 Console

Estado inicial mostra saudação curta, status `SYSTEM: ONLINE/OFFLINE` e cinco opções:

1. **REPOSITÓRIO** — varredura completa ou área nomeada;
2. **MUDANÇAS** — branch contra base, ref ou commit;
3. **DEPENDÊNCIAS** — lockfiles contra OSV;
4. **PATCHES** — `all`, `high` ou IDs de findings;
5. **THREAT INTEL** — atualização assinada por checksum do pacote.

O formulário se adapta à operação. Campos comuns: diretório, modelo opcional e esforço quando aplicável (`low`, `medium`, `high`, `max`, com `medium` default). Patches pedem uma execução/relatório atual e mostram que o preflight pode exigir novo scan. Dependências e refresh exibem aviso de rede antes da execução, sem afirmar offline quando o `osv-scanner` não foi detectado.

O seletor de diretório usa uma caixa de path e um navegador de pastas via `fs.list`; não usa upload nem envia o repositório ao backend web. A ação primária é `EXECUTAR SCAN_` ou o verbo equivalente da operação.

Se os comandos não estiverem instalados, uma tela de pré-requisitos mostra quais faltam e um link para a documentação oficial; não tenta instalação automática.

### 8.3 Execução

A tela de detalhe contém:

- operação, repositório, session ID, tempo decorrido e estado real;
- timeline curta de etapas observadas;
- terminal de mensagens com auto-scroll opcional e pausa;
- custo/tokens somente se fornecidos pelo OpenCode;
- botão `INTERROMPER` com confirmação;
- cartões de perguntas/formulários e permissões pendentes.

Logs técnicos podem ser expandidos; a visão default resume eventos para evitar uma parede de texto. Atualizações `aria-live` são agregadas para não anunciar cada token.

### 8.4 Histórico

Tabela/lista com data, operação, repositório, estado, verificação e quantidade de findings por severidade quando disponível. Filtros por operação/estado e busca por path/título. O detalhe abre a execução ou o relatório. Skeletons representam carregamento e um `Empty` orienta o primeiro scan.

### 8.5 Relatório

- banner de verificação fiel ao stamp;
- cobertura, revisão, esforço e intel pack quando disponíveis;
- tabela de findings do JSONL com severidade, título e localização;
- relatório Markdown renderizado como HTML sanitizado;
- downloads de Markdown, JSONL e SARIF;
- lista de patches e notas quando existentes, marcados `UNTESTED`, apenas com download/visualização.

Não existe botão `aplicar patch`. A UI não declara uma dependência OSV como finding verificado pelo painel.

### 8.6 Configurações

O painel diagonal abre:

- status/versão/URL pública da conexão OpenCode;
- lista de integrações e provedores disponíveis;
- formulário de chave para a integração escolhida, com botão de mostrar/ocultar apenas enquanto o campo está sendo editado;
- modelo default escolhido entre os modelos habilitados;
- preferências visuais locais: scanlines e movimento reduzido;
- aviso de que chaves são armazenadas pelo OpenCode, não pelo histórico da aplicação.

Depois de salvar, o campo de chave é limpo. A UI mostra somente estado de conexão, nunca o segredo armazenado. Preferências visuais não secretas podem usar `localStorage`; modelo e conexão são reconciliados com o OpenCode/backend.

## 9. Segurança

- Servidor associa-se a loopback por default; expor em outra interface exige configuração explícita e aviso.
- Sem CORS permissivo; frontend e backend são same-origin em produção.
- Allowlist de comandos e validação de argumentos impedem shell arbitrário.
- Paths de artefatos precisam pertencer ao diretório de relatório associado ao run; traversal e tipos arbitrários são recusados.
- O backend redige `Authorization`, chaves e valores de campos sensíveis em logs e erros.
- Nenhum segredo em HTML, WASM, SSE, SQLite ou `localStorage`.
- Permissões originais do agente permanecem; a aplicação não amplia `bash` ou `edit` automaticamente.
- Conteúdo de repositórios e relatórios é tratado como dado. Markdown é sanitizado; HTML bruto, scripts e URLs perigosas não são executados.
- Avisos de trust são mantidos: analisar código não confiável exige sandbox externa; a UI não é sandbox.
- Nenhuma operação de patch aplica, commita ou envia alterações.

## 10. Responsividade e acessibilidade

- Desktop em duas colunas apenas na execução/relatório; mobile em coluna única.
- Controles com foco visível, labels, navegação por teclado e focus trap herdado dos primitives.
- Contraste mínimo WCAG AA para texto e controles essenciais.
- Alvos de toque adequados e status não comunicados apenas por cor.
- Scanlines não reduzem a opacidade do texto; animações são removidas com movimento reduzido.
- Terminal tem alternativa de texto estático e controle de auto-scroll.

## 11. Validação e testes

- Unitários: construção dos cinco comandos (incluindo o relatório explícito de patches), validação de argumentos, transições de estado, filtros, regras de artefatos por operação, redação de segredos, rejeição de URLs não-loopback e prevenção de path traversal.
- Contrato: servidor OpenCode falso baseado no snapshot `v2.5.1`, cobrindo criação de sessão, command, SSE com desconexão, ressincronização, formulários, permissões, leitura de relatórios, refresh sem artefatos e patch sobre relatório existente.
- Frontend: formulários dinâmicos, estados vazio/offline/loading/erro, diálogos por teclado e renderização de severidades/verificação.
- Integração: fluxo completo contra mock, sem exigir chave ou executar um scan real.
- Verificação obrigatória: formatação, testes Rust, Clippy e build de produção Trunk/Axum.
- Teste manual posterior com OpenCode real é opcional e depende de instalação/credenciais da pessoa; não será simulado como se tivesse ocorrido.

## 12. Decisões deixadas ao implementador

- Organização interna dos módulos dentro de `web`, `server` e `shared`.
- Paginação específica de mensagens e limites de buffer do terminal, desde que haja ressincronização e backpressure.
- Biblioteca Rust de Markdown/sanitização, desde que HTML bruto e URLs perigosas sejam neutralizados.
- Melhor equivalente visual entre `Sheet` e `Drawer` após verificar a API atual do `nocomponents`.
- Launcher empacotado para usuário final, fora do escopo inicial.

## 13. Critério de pronto

A primeira versão está pronta quando compila em produção, executa os cinco comandos por uma API mock fiel, cobre eventos/formulários/permissões, apresenta histórico e artefatos, mantém segredos fora do cliente persistente, possui responsividade/teclado básicos e entrega a estética descrita sem ocultar falhas ou estados de verificação.
