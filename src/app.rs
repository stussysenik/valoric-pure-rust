//! App component — the root view.

use leptos::prelude::*;
use super::state::{Store, Action, Panel};
use super::components::Sidebar;
use super::components::ChatPanel;
use super::components::Viewer;

#[component]
pub fn App() -> impl IntoView {
    // Provide the store
    let store = Store::new();
    provide_context(store.clone());

    view! {
        <div class="valoric-app">
            <Sidebar />
            <div class="main-area">
                <TabBar />
                <PanelContent />
            </div>
            <Viewer />
        </div>
    }
}

#[component]
fn TabBar() -> impl IntoView {
    let store = use_context::<Store>().expect("Store not provided");
    let model = store.model;

    view! {
        <div class="tab-bar">
            {move || {
                let chat = store.clone();
                let insp = store.clone();
                let hist = store.clone();
                view! {
                    <>
                        <button
                            class="tab"
                            class:active=move || model.get().selected_panel == Panel::Chat
                            on:click=move |_| chat.dispatch(Action::SelectPanel(Panel::Chat))
                        >
                            "Chat"
                        </button>
                        <button
                            class="tab"
                            class:active=move || model.get().selected_panel == Panel::Inspector
                            on:click=move |_| insp.dispatch(Action::SelectPanel(Panel::Inspector))
                        >
                            "Inspector"
                        </button>
                        <button
                            class="tab"
                            class:active=move || model.get().selected_panel == Panel::History
                            on:click=move |_| hist.dispatch(Action::SelectPanel(Panel::History))
                        >
                            "History"
                        </button>
                    </>
                }
            }}
        </div>
    }
}

#[component]
fn PanelContent() -> impl IntoView {
    let store = use_context::<Store>().expect("Store not provided");
    let model = store.model;

    view! {
        <div class="panel-content">
            <Show when=move || model.get().selected_panel == Panel::Chat>
                <ChatPanel />
            </Show>
            <Show when=move || model.get().selected_panel == Panel::Inspector>
                <InspectorPanel />
            </Show>
            <Show when=move || model.get().selected_panel == Panel::History>
                <HistoryPanel />
            </Show>
        </div>
    }
}

#[component]
fn InspectorPanel() -> impl IntoView {
    let store = use_context::<Store>().expect("Store not provided");
    let model = store.model;

    view! {
        <div class="inspector">
            <div class="inspector-section">
                <div class="inspector-title">"Current Document"</div>
                <div class="inspector-kv">
                    <span class="inspector-k">"ID"</span>
                    <span class="inspector-v">
                        {move || match &model.get().current_doc {
                            Some(doc) => doc.id.clone(),
                            None => "—".to_string(),
                        }}
                    </span>
                </div>
                <div class="inspector-kv">
                    <span class="inspector-k">"Name"</span>
                    <span class="inspector-v">
                        {move || match &model.get().current_doc {
                            Some(doc) => doc.name.clone(),
                            None => "—".to_string(),
                        }}
                    </span>
                </div>
                <div class="inspector-kv">
                    <span class="inspector-k">"Cells"</span>
                    <span class="inspector-v">
                        {move || format!("{}", model.get().docs.len())}
                    </span>
                </div>
            </div>
            <div class="inspector-section">
                <div class="inspector-title">"Generation Settings"</div>
                <div class="inspector-kv">
                    <span class="inspector-k">"Scope"</span>
                    <span class="inspector-v">
                        {move || format!("{:?}", model.get().gen_settings.scope)}
                    </span>
                </div>
                <div class="inspector-kv">
                    <span class="inspector-k">"Length"</span>
                    <span class="inspector-v">
                        {move || format!("{:?}", model.get().gen_settings.length)}
                    </span>
                </div>
                <div class="inspector-kv">
                    <span class="inspector-k">"Style"</span>
                    <span class="inspector-v">
                        {move || format!("{:?}", model.get().gen_settings.style)}
                    </span>
                </div>
            </div>
            <div class="inspector-section">
                <div class="inspector-title">"Documents"</div>
                <DocList />
            </div>
        </div>
    }
}

#[component]
fn HistoryPanel() -> impl IntoView {
    let store = use_context::<Store>().expect("Store not provided");
    let model = store.model;

    view! {
        <div class="history-panel">
            <div class="inspector-title">"Version History"</div>
            <div class="version-list">
                <For
                    each=move || model.get().versions.clone()
                    key=|v| v.id.clone()
                    children=move |version| view! {
                        <div class="version-item">
                            <span class="version-label">{version.label.clone()}</span>
                            <span class="version-time">{version.timestamp.clone()}</span>
                        </div>
                    }
                />
            </div>
        </div>
    }
}

#[component]
fn DocList() -> impl IntoView {
    let store = use_context::<Store>().expect("Store not provided");
    let model = store.model;

    view! {
        <div class="doc-list">
            <For
                each=move || model.get().docs.clone()
                key=|d| d.id.clone()
                children=move |doc| {
                    let doc_id = doc.id.clone();
                    let doc_name = doc.name.clone();
                    let doc_meta = doc.created_at.clone();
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
                            <span class="doc-item-meta">{doc_meta}</span>
                        </div>
                    }
                }
            />
        </div>
    }
}