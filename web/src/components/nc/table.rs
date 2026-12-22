use leptos::prelude::*;

#[component]
pub fn Table(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <table class=format!("security-table {class}")>
            {children()}
        </table>
    }
}

#[component]
pub fn THead(children: Children) -> impl IntoView {
    view! { <thead>{children()}</thead> }
}

#[component]
pub fn TBody(children: Children) -> impl IntoView {
    view! { <tbody>{children()}</tbody> }
}

#[component]
pub fn Tr(children: Children) -> impl IntoView {
    view! { <tr>{children()}</tr> }
}

#[component]
pub fn Th(children: Children) -> impl IntoView {
    view! { <th>{children()}</th> }
}

#[component]
pub fn Td(children: Children) -> impl IntoView {
    view! { <td>{children()}</td> }
}
