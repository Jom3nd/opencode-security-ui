// terminal_bridge.js — Bridge entre xterm.js e WebSocket PTY do backend
// UMD: expõe window.OscTerminal com mount/start/stop/clear/focus/dispose

(function (root, factory) {
    if (typeof define === 'function' && define.amd) {
        define([], factory);
    } else if (typeof module === 'object' && module.exports) {
        module.exports = factory();
    } else {
        root.OscTerminal = factory();
    }
}(typeof self !== 'undefined' ? self : this, function () {
    'use strict';

    let term = null;
    let fitAddon = null;
    let ws = null;
    let statusCb = null;
    let resizeObserver = null;
    let hostEl = null;
    let currentMode = 'stopped';

    function setStatus(state, mode, message) {
        currentMode = state;
        if (statusCb) {
            try {
                statusCb(JSON.stringify({ state, mode, message }));
            } catch (_) {}
        }
    }

    function sendStartMessage(options) {
        if (!ws || ws.readyState !== WebSocket.OPEN) return;
        const msg = {
            type: 'start',
            mode: options.mode,
            directory: options.directory,
            model: options.model || '',
            cols: options.cols || 0,
            rows: options.rows || 0,
        };
        ws.send(JSON.stringify(msg));
    }

    function connectWebSocket(options) {
        if (ws) {
            try { ws.close(); } catch (_) {}
            ws = null;
        }
        const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
        const wsUrl = `${proto}//${location.host}/api/terminal/ws`;
        console.log('[OscTerminal] conectando WebSocket:', wsUrl);
        ws = new WebSocket(wsUrl);
        ws.binaryType = 'arraybuffer';

        ws.onopen = () => {
            console.log('[OscTerminal] WebSocket aberto, enviando start');
            sendStartMessage(options);
        };

        ws.onmessage = (event) => {
            if (typeof event.data === 'string') {
                try {
                    const json = JSON.parse(event.data);
                    if (json.type === 'started') {
                        console.log('[OscTerminal] PTY iniciado, modo:', json.mode);
                        setStatus('running', json.mode, '');
                    } else if (json.type === 'error') {
                        console.error('[OscTerminal] erro do servidor:', json.message);
                        setStatus('error', options.mode, json.message || 'erro desconhecido');
                        if (term) {
                            term.write('\r\n\x1b[31m[ERRO] ' + (json.message || 'erro desconhecido') + '\x1b[0m\r\n');
                        }
                    }
                } catch (_) {}
            } else if (event.data instanceof ArrayBuffer || event.data instanceof Blob) {
                if (term) {
                    const data = event.data instanceof Blob
                        ? new Uint8Array(event.data)
                        : new Uint8Array(event.data);
                    term.write(data);
                }
            }
        };

        ws.onclose = () => {
            console.log('[OscTerminal] WebSocket fechado, modo atual:', currentMode);
            if (currentMode === 'starting') {
                setStatus('error', options.mode, 'falha ao iniciar PTY (verifique se o shell ou opencode estão instalados)');
                if (term) {
                    term.write('\r\n\x1b[31m[ERRO] Falha ao iniciar o terminal. Verifique o console do navegador para detalhes.\x1b[0m\r\n');
                }
            } else if (currentMode !== 'stopped') {
                setStatus('stopped', options.mode, 'conexão encerrada');
            }
        };

        ws.onerror = (err) => {
            console.error('[OscTerminal] erro WebSocket:', err);
            setStatus('error', options.mode, 'erro de conexão WebSocket');
        };
    }

    function OscTerminal() {}

    OscTerminal.prototype.mount = function (hostId, onStatusJson) {
        console.log('[OscTerminal] mount chamada:', hostId);
        hostEl = document.getElementById(hostId);
        if (!hostEl) {
            console.error('OscTerminal: host element not found:', hostId);
            return;
        }
        statusCb = onStatusJson;

        // Carrega xterm e addon-fit se ainda não carregados
        if (typeof Terminal === 'undefined' || typeof FitAddon === 'undefined') {
            console.error('OscTerminal: xterm.js ou addon-fit não carregados');
            return;
        }

        term = new Terminal({
            cursorBlink: true,
            fontFamily: "'JetBrains Mono', 'Cascadia Code', Consolas, monospace",
            fontSize: 13,
            theme: {
                background: '#030806',
                foreground: '#5af78e',
                cursor: '#5af78e',
                selectionBackground: '#1f5f3a',
            },
            allowProposedApi: true,
        });

        fitAddon = new FitAddon.FitAddon();
        term.loadAddon(fitAddon);

        term.open(hostEl);
        fitAddon.fit();

        // ResizeObserver para redimensionar automaticamente
        resizeObserver = new ResizeObserver(() => {
            if (term && fitAddon) {
                fitAddon.fit();
                if (ws && ws.readyState === WebSocket.OPEN) {
                    ws.send(JSON.stringify({
                        type: 'resize',
                        cols: term.cols,
                        rows: term.rows,
                    }));
                }
            }
        });
        resizeObserver.observe(hostEl);

        // Envia input do terminal para o WebSocket
        term.onData((data) => {
            if (ws && ws.readyState === WebSocket.OPEN) {
                ws.send(JSON.stringify({ type: 'input', data }));
            }
        });

        setStatus('stopped', 'shell', 'pronto');
        console.log('[OscTerminal] mount concluído, terminal pronto');
    };

    OscTerminal.prototype.start = function (optionsJson) {
        console.log('[OscTerminal] start chamada com:', optionsJson);
        if (!term) {
            console.error('[OscTerminal] start ignorada: term não inicializado (mount não executado)');
            return;
        }
        let options;
        try {
            options = JSON.parse(optionsJson);
        } catch (_) {
            return;
        }
        // Substitui 0 por dimensões reais do terminal
        if (!options.cols || options.cols === 0) options.cols = term.cols;
        if (!options.rows || options.rows === 0) options.rows = term.rows;
        setStatus('starting', options.mode, 'iniciando...');
        connectWebSocket(options);
    };

    OscTerminal.prototype.stop = function () {
        if (ws) {
            try { ws.close(); } catch (_) {}
            ws = null;
        }
        setStatus('stopped', 'shell', 'parado');
    };

    OscTerminal.prototype.clear = function () {
        if (term) {
            term.clear();
        }
    };

    OscTerminal.prototype.focus = function () {
        if (term) {
            term.focus();
        }
    };

    OscTerminal.prototype.dispose = function () {
        this.stop();
        if (resizeObserver) {
            resizeObserver.disconnect();
            resizeObserver = null;
        }
        if (term) {
            term.dispose();
            term = null;
        }
        fitAddon = null;
        hostEl = null;
        statusCb = null;
        currentMode = 'stopped';
    };

    return new OscTerminal();
}));