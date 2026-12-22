//! Diálogo para responder formulários pendentes do OpenCode.

use crate::components::nc::{Button, Dialog, Input, Label};
use crate::view_model::PendingForm;
use leptos::prelude::*;
use serde_json::{Map, Value};
use std::collections::HashMap;

#[component]
pub fn DynamicForm(
    form: Signal<Option<PendingForm>>,
    on_submit: Callback<(String, Value)>,
    on_close: Callback<()>,
) -> impl IntoView {
    let values = RwSignal::new(HashMap::<String, String>::new());

    let handle_submit = move |_: ()| {
        let Some(f) = form.get() else {
            return;
        };
        let current = values.get();
        let mut answer = Map::new();
        for field in &f.fields {
            let val = current.get(&field.name).cloned().unwrap_or_default();
            answer.insert(field.name.clone(), Value::String(val));
        }
        on_submit.run((f.form_id.clone(), serde_json::json!({ "answer": answer })));
        values.set(HashMap::new());
    };

    view! {
        <Dialog
            open=Signal::derive(move || form.get().is_some())
            title="ENTRADA SOLICITADA"
            on_close=on_close
        >
            {move || form.get().map(|f| view! {
                <div>
                    <p class="note-text">{f.title}</p>
                    {f.fields.into_iter().map(|field| {
                        let name_get = field.name.clone();
                        let name_set = field.name.clone();
                        let label = if field.required {
                            format!("{} *", field.label)
                        } else {
                            field.label
                        };
                        view! {
                            <div class="form-group">
                                <Label>{label}</Label>
                                <Input
                                    value=Signal::derive(move || {
                                        values.get().get(&name_get).cloned().unwrap_or_default()
                                    })
                                    placeholder=field.placeholder
                                    on_input=Callback::new(move |v| {
                                        values.update(|m| {
                                            m.insert(name_set.clone(), v);
                                        });
                                    })
                                />
                            </div>
                        }
                    }).collect::<Vec<_>>()}
                    <div class="dialog-actions">
                        <Button on_click=on_close>"CANCELAR"</Button>
                        <Button class="primary" on_click=Callback::new(handle_submit)>"ENVIAR RESPOSTA"</Button>
                    </div>
                </div>
            })}
        </Dialog>
    }
}
