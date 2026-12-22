use leptos::prelude::*;
use opencode_security_web::app::App;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
