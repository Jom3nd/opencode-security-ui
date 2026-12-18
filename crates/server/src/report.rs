use crate::error::Result;
use pulldown_cmark::{Parser, Options, html};
use ammonia::Builder;

pub fn sanitize_markdown(markdown: &str) -> Result<String> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = Parser::new_ext(markdown, opts);
    let mut html_out = String::new();
    html::push_html(&mut html_out, parser);
    let cleaned = Builder::default()
        .clean(&html_out)
        .into_owned();
    Ok(cleaned)
}

pub fn parse_jsonl_findings(content: &str) -> Vec<serde_json::Value> {
    content
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}
