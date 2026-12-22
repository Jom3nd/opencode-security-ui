use leptos::prelude::*;

#[component]
pub fn DataTable(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class="scroll-area">
            <table class=format!("security-table data-table {class}")>
                {children()}
            </table>
        </div>
    }
}
