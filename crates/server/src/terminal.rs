//! Terminal local (PTY) e validações de segurança.

use portable_pty::{CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde::Deserialize;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use url::Url;

/// Modo de sessão do terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalMode {
    Shell,
    Opencode,
}

impl TerminalMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Shell => "shell",
            Self::Opencode => "opencode",
        }
    }
}

/// Pedido já validado para abrir uma sessão PTY.
#[derive(Debug)]
pub struct StartRequest {
    pub mode: TerminalMode,
    pub directory: PathBuf,
    pub model: Option<String>,
    pub cols: usize,
    pub rows: usize,
}

#[derive(Deserialize)]
struct RawStart {
    #[serde(rename = "type")]
    kind: String,
    mode: String,
    #[serde(default)]
    directory: String,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    cols: u32,
    #[serde(default)]
    rows: u32,
}

fn clamp_dimensions(cols: u32, rows: u32) -> (usize, usize) {
    let dim = |value: u32, fallback: usize| {
        if value == 0 {
            fallback
        } else {
            usize::try_from(value).unwrap_or(500).clamp(10, 500)
        }
    };
    (dim(cols, 120), dim(rows, 30))
}

/// Interpreta e valida a primeira mensagem JSON enviada pelo cliente WebSocket.
pub fn parse_start_message(input: &str) -> Result<StartRequest, String> {
    let raw: RawStart =
        serde_json::from_str(input).map_err(|e| format!("mensagem inválida: {e}"))?;
    if raw.kind != "start" {
        return Err("primeira mensagem deve ser do tipo start".to_string());
    }
    let mode = match raw.mode.as_str() {
        "shell" => TerminalMode::Shell,
        "opencode" => TerminalMode::Opencode,
        _ => return Err("modo inválido (use shell ou opencode)".to_string()),
    };
    let directory = validate_directory(&raw.directory)?;
    let model = match raw
        .model
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
    {
        Some(model) if mode == TerminalMode::Opencode => {
            validate_model(model)?;
            Some(model.to_string())
        }
        _ => None,
    };
    let (cols, rows) = clamp_dimensions(raw.cols, raw.rows);
    Ok(StartRequest {
        mode,
        directory,
        model,
        cols,
        rows,
    })
}

/// Valida que o diretório é absoluto e existe como diretório.
pub fn validate_directory(path: &str) -> Result<PathBuf, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("diretório vazio".to_string());
    }
    let candidate = PathBuf::from(trimmed);
    if !candidate.is_absolute() {
        return Err("diretório deve ser absoluto".to_string());
    }
    if !candidate.is_dir() {
        return Err(format!("diretório não encontrado: {}", candidate.display()));
    }
    Ok(candidate)
}

/// Valida um identificador de modelo `provider/model[#variant]`.
pub fn validate_model(model: &str) -> Result<(), String> {
    let len = model.len();
    if len == 0 || len > 200 {
        return Err("modelo inválido".to_string());
    }
    let mut chars = model.chars();
    let first = chars.next().unwrap_or_default();
    if !first.is_ascii_alphanumeric() {
        return Err("modelo inválido".to_string());
    }
    if !chars.all(|c| {
        c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '/' | '@' | '#' | '+' | '-')
    }) {
        return Err("modelo contém caracteres inválidos".to_string());
    }
    Ok(())
}

/// Argumentos para o subcomando interativo `opencode mini`.
pub fn opencode_args(model: Option<&str>) -> Vec<String> {
    let mut args = vec!["mini".to_string()];
    if let Some(model) = model.map(str::trim).filter(|m| !m.is_empty()) {
        args.push("--model".to_string());
        args.push(model.to_string());
    }
    args
}

fn normalized_authority(url: &Url) -> Option<String> {
    let host = url.host_str()?.to_ascii_lowercase();
    let host = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host
    };
    match url.port() {
        Some(port) => Some(format!("{host}:{port}")),
        None => Some(host),
    }
}

/// Aceita `Origin` ausente ou equivalente ao cabeçalho `Host` via HTTP.
pub fn origin_allowed(origin: Option<&str>, host: Option<&str>) -> bool {
    let Some(host) = host.map(str::trim).filter(|h| !h.is_empty()) else {
        return false;
    };
    let origin = origin.map(str::trim).filter(|o| !o.is_empty());
    let Some(origin) = origin else {
        return true;
    };
    let Ok(origin_url) = Url::parse(origin) else {
        return false;
    };
    if origin_url.scheme() != "http" {
        return false;
    }
    let Ok(host_url) = Url::parse(&format!("http://{host}")) else {
        return false;
    };
    normalized_authority(&origin_url) == normalized_authority(&host_url)
}

/// Diretório inicial padrão para o terminal.
pub fn default_directory() -> PathBuf {
    for key in ["HOME", "USERPROFILE"] {
        if let Ok(value) = std::env::var(key) {
            let path = PathBuf::from(value);
            if path.is_dir() {
                return path;
            }
        }
    }
    std::env::current_dir()
        .ok()
        .filter(|p| p.is_dir())
        .unwrap_or_else(std::env::temp_dir)
}

fn find_in_path(names: &[&str]) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn find_executable(name: &str) -> Option<PathBuf> {
    let direct = Path::new(name);
    if direct.is_file() {
        return Some(direct.to_path_buf());
    }
    let mut candidates: Vec<String> = Vec::new();
    #[cfg(windows)]
    {
        let has_extension = direct.extension().is_some();
        if !has_extension {
            for ext in ["exe", "cmd", "bat", "ps1"] {
                candidates.push(format!("{name}.{ext}"));
            }
        }
        candidates.push(name.to_string());
    }
    #[cfg(not(windows))]
    {
        candidates.push(name.to_string());
    }
    let refs: Vec<&str> = candidates.iter().map(String::as_str).collect();
    find_in_path(&refs)
}

/// Shell interativo padrão para o sistema operacional.
pub fn shell_spec() -> (String, Vec<String>) {
    #[cfg(windows)]
    {
        let shell = find_in_path(&["pwsh.exe"])
            .or_else(|| find_in_path(&["powershell.exe"]))
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "powershell.exe".to_string());
        // -NoExit mantém o shell aberto dentro do PTY após comandos iniciais.
        (shell, vec!["-NoLogo".to_string(), "-NoExit".to_string()])
    }
    #[cfg(not(windows))]
    {
        let shell = std::env::var("SHELL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && Path::new(s).is_file())
            .unwrap_or_else(|| "/bin/sh".to_string());
        (shell, Vec::new())
    }
}

pub(crate) fn resolve_opencode_binary() -> Option<PathBuf> {
    // Garante que diretórios globais do npm e do cargo estejam no PATH,
    // onde o OpenCode CLI costuma ser instalado (ex.: npm i -g opencode-ai).
    if cfg!(windows) {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            for extra in [
                format!("{profile}\\AppData\\Roaming\\npm"),
                format!("{profile}\\.cargo\\bin"),
            ] {
                let p = PathBuf::from(&extra);
                if p.is_dir() {
                    let new_paths: Vec<PathBuf> =
                        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                            .collect();
                    if !new_paths.contains(&p) {
                        let mut all = new_paths;
                        all.push(p.clone());
                        let joined = all
                            .iter()
                            .map(|p| p.to_string_lossy().into_owned())
                            .collect::<Vec<_>>()
                            .join(";");
                        unsafe { std::env::set_var("PATH", &joined) };
                    }
                }
            }
        }
    }

    if let Ok(configured) = std::env::var("OPENCODE_BIN") {
        let configured = configured.trim();
        if !configured.is_empty() {
            return find_executable(configured);
        }
    }
    #[cfg(windows)]
    {
        find_in_path(&["opencode.exe"])
            .or_else(|| find_in_path(&["opencode.cmd"]))
            .or_else(|| find_in_path(&["opencode.ps1"]))
    }
    #[cfg(not(windows))]
    {
        find_in_path(&["opencode"])
    }
}

fn wrap_opencode_binary(path: &Path, mut args: Vec<String>) -> (String, Vec<String>) {
    let path_str = path.to_string_lossy().into_owned();
    #[cfg(windows)]
    {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if matches!(ext.as_str(), "cmd" | "bat") {
            let mut wrapped = vec!["/C".to_string(), path_str];
            wrapped.append(&mut args);
            return ("cmd.exe".to_string(), wrapped);
        }
        if ext == "ps1" {
            let mut wrapped = vec![
                "-NoProfile".to_string(),
                "-ExecutionPolicy".to_string(),
                "Bypass".to_string(),
                "-File".to_string(),
                path_str,
            ];
            wrapped.append(&mut args);
            return ("powershell.exe".to_string(), wrapped);
        }
    }
    (path_str, args)
}

/// Indica se o executável do OpenCode foi encontrado no PATH/configuração.
pub fn opencode_available() -> bool {
    resolve_opencode_binary().is_some()
}

/// Resolve programa e argumentos para iniciar `opencode mini` (com modelo opcional).
pub fn resolve_opencode_command(model: Option<&str>) -> Result<(String, Vec<String>), String> {
    let binary = resolve_opencode_binary().ok_or_else(|| {
        "OpenCode CLI não encontrado (instale com `npm i -g opencode-ai` ou defina OPENCODE_BIN)"
            .to_string()
    })?;
    Ok(wrap_opencode_binary(&binary, opencode_args(model)))
}

/// Sessão PTY ativa com processo filho; encerrar o objeto mata o processo.
pub struct TerminalSession {
    master: Box<dyn MasterPty + Send>,
    reader: Option<Box<dyn Read + Send>>,
    writer: Option<Box<dyn Write + Send>>,
    child: Box<dyn portable_pty::Child + Send + Sync>,
    killed: bool,
}

impl TerminalSession {
    pub fn write(&mut self, bytes: &[u8]) -> Result<(), String> {
        let writer = self
            .writer
            .as_mut()
            .ok_or_else(|| "sessão do terminal encerrada".to_string())?;
        writer
            .write_all(bytes)
            .and_then(|_| writer.flush())
            .map_err(|e| format!("falha ao escrever no terminal: {e}"))
    }

    pub fn resize(&mut self, cols: usize, rows: usize) -> Result<(), String> {
        self.master
            .resize(PtySize {
                rows: rows.clamp(10, 500) as u16,
                cols: cols.clamp(10, 500) as u16,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| format!("falha ao redimensionar terminal: {e}"))
    }

    pub fn take_reader(&mut self) -> Option<Box<dyn Read + Send>> {
        self.reader.take()
    }

    pub fn kill(&mut self) {
        if self.killed {
            return;
        }
        self.killed = true;
        #[cfg(windows)]
        if let Some(pid) = self.child.process_id() {
            use std::os::windows::process::CommandExt;
            use std::process::{Command, Stdio};
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/T", "/F"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
        let _ = self.child.kill();
        self.writer.take();
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        self.kill();
    }
}

fn spawn_pty(
    program: &str,
    args: &[String],
    cwd: &Path,
    cols: usize,
    rows: usize,
) -> Result<TerminalSession, String> {
    let size = PtySize {
        rows: rows.clamp(10, 500) as u16,
        cols: cols.clamp(10, 500) as u16,
        pixel_width: 0,
        pixel_height: 0,
    };
    let pair = native_pty_system()
        .openpty(size)
        .map_err(|e| format!("falha ao abrir PTY: {e}"))?;
    let mut command = CommandBuilder::new(program);
    command.args(args.iter().map(String::as_str));
    command.cwd(cwd);
    command.env("TERM", "xterm-256color");
    command.env("COLORTERM", "truecolor");
    let child = pair
        .slave
        .spawn_command(command)
        .map_err(|e| format!("falha ao iniciar {program}: {e}"))?;
    let reader = pair
        .master
        .try_clone_reader()
        .map_err(|e| format!("falha ao ler PTY: {e}"))?;
    let writer = pair
        .master
        .take_writer()
        .map_err(|e| format!("falha ao escrever PTY: {e}"))?;
    Ok(TerminalSession {
        master: pair.master,
        reader: Some(reader),
        writer: Some(writer),
        child,
        killed: false,
    })
}

/// Inicia um shell interativo no diretório informado.
pub fn spawn_shell(cwd: &Path, cols: usize, rows: usize) -> Result<TerminalSession, String> {
    let (program, args) = shell_spec();
    spawn_pty(&program, &args, cwd, cols, rows)
}

/// Inicia `opencode mini` (com `--model` opcional) no diretório informado.
pub fn spawn_opencode(
    cwd: &Path,
    model: Option<&str>,
    cols: usize,
    rows: usize,
) -> Result<TerminalSession, String> {
    let model = model.map(str::trim).filter(|m| !m.is_empty());
    if let Some(model) = model {
        validate_model(model)?;
    }
    let (program, args) = resolve_opencode_command(model)?;
    spawn_pty(&program, &args, cwd, cols, rows)
}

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
        assert!(
            validate_directory(&format!(
                "{}{}__does_not_exist__",
                std::env::temp_dir().display(),
                std::path::MAIN_SEPARATOR
            ))
            .is_err()
        );
    }

    #[test]
    fn origin_must_be_absent_or_match_host() {
        assert!(origin_allowed(None, Some("127.0.0.1:8080")));
        assert!(origin_allowed(
            Some("http://127.0.0.1:8080"),
            Some("127.0.0.1:8080")
        ));
        assert!(origin_allowed(
            Some("http://localhost:7000"),
            Some("localhost:7000")
        ));
        assert!(!origin_allowed(
            Some("http://evil.example"),
            Some("127.0.0.1:8080")
        ));
        assert!(!origin_allowed(
            Some("http://127.0.0.1:9999"),
            Some("127.0.0.1:8080")
        ));
        assert!(!origin_allowed(Some("http://127.0.0.1:8080"), None));
    }

    #[test]
    fn start_message_parses_and_clamps_dimensions() {
        let dir = default_directory();
        let dir_json = serde_json::to_string(&dir.to_string_lossy()).unwrap();
        let input = format!(
            r#"{{"type":"start","mode":"opencode","directory":{dir_json},"model":"provider/model#1","cols":0,"rows":9999}}"#
        );
        let start = parse_start_message(&input).expect("start válido");
        assert_eq!(start.mode, TerminalMode::Opencode);
        assert_eq!(start.directory, dir);
        assert_eq!(start.model.as_deref(), Some("provider/model#1"));
        assert_eq!((start.cols, start.rows), (120, 500));
    }

    #[test]
    fn start_message_rejects_invalid_inputs() {
        let dir = default_directory();
        let dir_json = serde_json::to_string(&dir.to_string_lossy()).unwrap();
        let bad = [
            r#"{"type":"other","mode":"shell","directory":"."}"#.to_string(),
            format!(r#"{{"type":"start","mode":"rm","directory":{dir_json}}}"#),
            format!(
                r#"{{"type":"start","mode":"opencode","directory":{dir_json},"model":"-evil"}}"#
            ),
            r#"{"type":"start","mode":"shell","directory":"relative/path"}"#.to_string(),
        ];
        for input in bad {
            assert!(parse_start_message(&input).is_err(), "{input}");
        }
    }
}
