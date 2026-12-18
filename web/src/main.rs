use opencode_security_web::app::*;
use leptos::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main() {
    _ = console_error_panic_hook::set_once();
    mount_to_body(App);
}
