//! Discrete Math Lab web app (Leptos CSR, built with Trunk).

mod app;
mod chapters;
mod registry;
mod route;
mod theme;

fn main() {
    // index.html already applied the stored theme before first paint; this
    // keeps the attribute right when that inline script was blocked.
    theme::apply(theme::load());
    // A Rust panic becomes a readable console error.
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
