//! Discrete Math Lab web app (Leptos CSR, built with Trunk).

mod app;
mod registry;
mod route;

fn main() {
    // A Rust panic becomes a readable console error.
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
