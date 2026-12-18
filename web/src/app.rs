use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::*;

use crate::components::shell::AppShell;
use crate::pages::ConsolePage;
use crate::pages::HistoryPage;
use crate::pages::RunPage;
use crate::pages::ReportPage;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Title>"OPENCODE // SECURITY"</Title>
        <AppShell>
            <Router default_redirect=vec![Param::new("path", "/")]>
                <Routes fallback=|| view! { <p>"Not found."</p> }>
                    <Route path=path!("/") view=ConsolePage />
                    <Route path=path!("/history") view=HistoryPage />
                    <Route path=path!("/runs/:id") view=RunPage />
                    <Route path=path!("/runs/:id/report") view=ReportPage />
                </Routes>
            </Router>
        </AppShell>
    }
}
