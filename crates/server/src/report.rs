//! Renderização e parsing seguro de relatórios (§8.5, §9.7).
//! HTML bruto do Markdown é tratado como texto e o HTML gerado passa por
//! Ammonia, neutralizando scripts, atributos de evento e URLs perigosas.

use crate::error::ServerError;
type Result<T> = std::result::Result<T, ServerError>;
use ammonia::Builder;
use pulldown_cmark::{Event, Options, Parser, html};
use std::collections::HashSet;

/// Converte Markdown em HTML sanitizado. Tags HTML cruas não são confiadas:
/// viram texto escapado antes da renderização.
pub fn sanitize_markdown(markdown: &str) -> Result<String> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(markdown, opts).map(|event| match event {
        Event::Html(html) => Event::Text(html),
        other => other,
    });

    let mut html_out = String::new();
    html::push_html(&mut html_out, parser);

    let mut allowed_schemes = HashSet::new();
    allowed_schemes.insert("http");
    allowed_schemes.insert("https");
    allowed_schemes.insert("mailto");

    let cleaned = Builder::default()
        .url_schemes(allowed_schemes)
        .link_rel(Some("noopener noreferrer"))
        .clean(&html_out)
        .to_string();
    Ok(cleaned)
}

/// Extrai linhas JSON do relatório JSONL sem alterar vereditos.
pub fn parse_jsonl_findings(content: &str) -> Vec<serde_json::Value> {
    content
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// Conta findings por severidade usando apenas dados presentes no JSONL.
/// Retorna JSON serializado no formato `{"critical":n,...}` ou `None` se o
/// relatório não tiver entradas reconhecíveis.
pub fn count_severities(content: &str) -> Option<String> {
    let findings = parse_jsonl_findings(content);
    if findings.is_empty() {
        return None;
    }
    let mut critical = 0usize;
    let mut high = 0usize;
    let mut medium = 0usize;
    let mut low = 0usize;
    for item in &findings {
        let sev = item
            .get("severity")
            .or_else(|| item.get("level"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_lowercase();
        match sev.as_str() {
            "critical" => critical += 1,
            "high" => high += 1,
            "medium" => medium += 1,
            "low" => low += 1,
            _ => {}
        }
    }
    Some(
        serde_json::json!({
            "critical": critical,
            "high": high,
            "medium": medium,
            "low": low,
        })
        .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_scripts_and_event_handlers() {
        let md = "# T\n\n<script>alert(1)</script>\n\n<img src=x onerror=alert(1)>\n\n[click](javascript:alert(1))";
        let html = sanitize_markdown(md).unwrap();
        assert!(!html.to_lowercase().contains("<script"));
        assert!(!html.to_lowercase().contains("<img"));
        assert!(!html.to_lowercase().contains("javascript:"));
        assert!(html.contains("<h1>T</h1>"));
    }

    #[test]
    fn preserves_tables_and_code() {
        let md = "| a | b |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn x() {}\n```";
        let html = sanitize_markdown(md).unwrap();
        assert!(html.contains("<table>"));
        assert!(html.contains("<code"));
    }

    #[test]
    fn counts_severity_from_jsonl() {
        let jsonl = r#"{"severity":"high","title":"x"}
{"severity":"critical","title":"y"}"#;
        let counts = count_severities(jsonl).unwrap();
        let v: serde_json::Value = serde_json::from_str(&counts).unwrap();
        assert_eq!(v["high"], 1);
        assert_eq!(v["critical"], 1);
    }
}
