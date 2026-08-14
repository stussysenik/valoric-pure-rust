//! Document viewer — renders IR nodes through the emit seam.

use leptos::prelude::*;
use crate::state::{Store, Action};

#[component]
pub fn Viewer() -> impl IntoView {
    let store = use_context::<Store>().expect("Store not provided");
    let model = store.model;

    view! {
        <div class="viewer">
            <div class="viewer-toolbar">
                <span class="viewer-doc-title">
                    {move || match &model.get().current_doc {
                        Some(doc) => doc.name.clone(),
                        None => "No document".to_string(),
                    }}
                </span>
                <span class="viewer-doc-meta">
                    {move || match &model.get().current_doc {
                        Some(_) => "IR • live render",
                        None => "—",
                    }}
                </span>
            </div>
            <div class="viewer-content">
                <Show when=move || model.get().current_doc.is_none()>
                    <div class="viewer-empty">
                        <p>"No document open."</p>
                        <p class="viewer-hint">"Open one from the sidebar, or ask the chat to generate one."</p>
                    </div>
                </Show>
                <Show when=move || model.get().current_doc.is_some()>
                    {move || model.get().current_doc.clone().map(|doc| {
                        view! { <div inner_html={doc.rendered_html} /> }
                    })}
                </Show>
            </div>
        </div>
    }
}