//! Páginas da aplicação (§8.2–8.6).

pub mod console;
pub mod history;
pub mod report;
pub mod run;
pub mod terminal;

pub use console::ConsolePage;
pub use history::HistoryPage;
pub use report::ReportPage;
pub use run::RunPage;
pub use terminal::TerminalPage;
