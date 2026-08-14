//! Valoric GUI — Leptos client-side renderer.
//!
//! This binary mounts the valoric web interface: sidebar navigation,
//! chat AI panel, document viewer, and the generation pipeline.
//! It consumes the `valoric` kernel crate (IR, canonical, emit, scale).

mod app;
mod components;
mod state;

use leptos::prelude::*;
use app::App;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> });
}
