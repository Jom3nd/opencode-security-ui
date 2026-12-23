//! Wrapper WASM para `window.OscTerminal` (vendor/terminal_bridge.js).

use js_sys::{Function, Object, Reflect};
use serde_json::Value;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;

fn osc_terminal() -> Result<Object, String> {
    let window = web_sys::window().ok_or("sem window")?;
    let osc = Reflect::get(&window, &"OscTerminal".into())
        .map_err(|_| "OscTerminal não encontrado no window".to_string())?;
    osc.dyn_into::<Object>()
        .map_err(|_| "OscTerminal não é um objeto".to_string())
}

fn call_method(method: &str, args: &[JsValue]) -> Result<(), String> {
    let osc = osc_terminal()?;
    let func = Reflect::get(&osc, &method.into())
        .map_err(|_| format!("método {method} não encontrado"))?;
    let func: Function = func
        .dyn_into()
        .map_err(|_| format!("{method} não é função"))?;
    func.call1(&osc, &args[0])
        .map_err(|e| format!("erro chamando {method}: {e:?}"))?;
    Ok(())
}

/// Monta o terminal no elemento `hostId` e registra callback de status JSON.
pub fn mount(host_id: &str, on_status: &Closure<dyn FnMut(String)>) -> Result<(), String> {
    call_method(
        "mount",
        &[host_id.into(), on_status.as_ref().clone()],
    )
}

/// Inicia sessão com opções JSON: `{mode, directory, model, cols, rows}`.
pub fn start(options: &Value) -> Result<(), String> {
    call_method("start", &[JsValue::from_str(&options.to_string())])
}

/// Para a sessão atual.
pub fn stop() -> Result<(), String> {
    let osc = osc_terminal()?;
    let func = Reflect::get(&osc, &"stop".into()).map_err(|_| "método stop não encontrado")?;
    let func: Function = func.dyn_into().map_err(|_| "stop não é função")?;
    func.call0(&osc)
        .map_err(|e| format!("erro chamando stop: {e:?}"))?;
    Ok(())
}

/// Limpa o terminal.
pub fn clear() -> Result<(), String> {
    let osc = osc_terminal()?;
    let func = Reflect::get(&osc, &"clear".into()).map_err(|_| "método clear não encontrado")?;
    let func: Function = func.dyn_into().map_err(|_| "clear não é função")?;
    func.call0(&osc)
        .map_err(|e| format!("erro chamando clear: {e:?}"))?;
    Ok(())
}

/// Foca o terminal.
pub fn focus() -> Result<(), String> {
    let osc = osc_terminal()?;
    let func = Reflect::get(&osc, &"focus".into()).map_err(|_| "método focus não encontrado")?;
    let func: Function = func.dyn_into().map_err(|_| "focus não é função")?;
    func.call0(&osc)
        .map_err(|e| format!("erro chamando focus: {e:?}"))?;
    Ok(())
}

/// Libera recursos (fecha WS, disposes xterm).
pub fn dispose() -> Result<(), String> {
    let osc = osc_terminal()?;
    let func =
        Reflect::get(&osc, &"dispose".into()).map_err(|_| "método dispose não encontrado")?;
    let func: Function = func.dyn_into().map_err(|_| "dispose não é função")?;
    func.call0(&osc)
        .map_err(|e| format!("erro chamando dispose: {e:?}"))?;
    Ok(())
}
