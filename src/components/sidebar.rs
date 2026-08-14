//! Sidebar navigation — panels, documents, tools.

use leptos::prelude::*;
use crate::state::{Store, Action, Panel};

#[component]
pub fn Sidebar() -> impl IntoView {
    let store = use_context::<Store>().expect("Store not provided");
    let model = store.model;

    view! {
        <aside class="sidebar">
            <div class="sidebar-brand">
                <span class="brand-mark">"◆"</span>
                <span class="brand-name">"Valoric"</span>
            </div>
            <nav class="sidebar-nav">
                {move || {
                    let chat_store = store.clone();
                    let insp_store = store.clone();
                    let hist_store = store.clone();
                    view! {
                        <>
                            <button
                                class="nav-item"
                                class:active=move || model.get().selected_panel == Panel::Chat
                                on:click=move |_| chat_store.dispatch(Action::SelectPanel(Panel::Chat))
                            >
                                "Chat"
                            </button>
                            <button
                                class="nav-item"
                                class:active=move || model.get().selected_panel == Panel::Inspector
                                on:click=move |_| insp_store.dispatch(Action::SelectPanel(Panel::Inspector))
                            >
                                "Inspector"
                            </button>
                            <button
                                class="nav-item"
                                class:active=move || model.get().selected_panel == Panel::History
                                on:click=move |_| hist_store.dispatch(Action::SelectPanel(Panel::History))
                            >
                                "History"
                            </button>
                        </>
                    }
                }}
            </nav>
            <div class="doc-list">
                <For
                    each=move || model.get().docs.clone()
                    key=|d| d.id.clone()
                    children=move |doc| {
                        let doc_id = doc.id.clone();
                        let doc_name = doc.name.clone();
                        let active_id = doc.id.clone();
                        view! {
                            <div
                                class="doc-item"
                                class:active=move || match &model.get().current_doc {
                                    Some(current) => current.id == active_id,
                                    None => false,
                                }
                                on:click=move |_| store.dispatch(Action::OpenDocument(doc_id.clone()))
                            >
                                <span class="doc-item-icon">"◆"</span>
                                <span class="doc-item-name">{doc_name}</span>
                            </div>
                        }
                    }
                />
            </div>
            <div class="sidebar-footer">
                <button
                    class="nav-item"
                    on:click=move |_| store.dispatch(Action::NewDocument)
                >
                    "+ New Document"
                </button>
                <span class="footer-label">"v0.1 • pure Rust"</span>
            </div>
        </aside>
    }
}