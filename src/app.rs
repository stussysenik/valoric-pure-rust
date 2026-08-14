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
    // Local selection state: the ids of up to two versions to compare.
    let selected = create_rw_signal::<Vec<String>>(vec![]);

    view! {
        <div class="history-panel">
            <div class="inspector-title">"Version History"</div>
            <div class="history-hint">
                {move || {
                    let sel = selected.get();
                    if sel.is_empty() {
                        "Select two versions to compare their structural diff.".to_string()
                    } else if sel.len() == 1 {
                        "Select one more version.".to_string()
                    } else {
                        format!("Comparing {} vs {}", sel[0], sel[1])
                    }
                }}
            </div>
            <div class="version-list">
                <For
                    each=move || model.get().versions.clone()
                    key=|v| v.id.clone()
                    children=move |version| {
                        let vid = version.id.clone();
                        let vid_sel = vid.clone();
                        let vid_click = vid.clone();
                        view! {
                            <div
                                class="version-item"
                                class:selected=move || selected.get().contains(&vid_sel)
                                on:click=move |_| {
                                    selected.update(|s| {
                                        if let Some(pos) = s.iter().position(|x| x == &vid_click) {
                                            s.remove(pos);
                                        } else if s.len() < 2 {
                                            s.push(vid_click.clone());
                                        } else {
                                            *s = vec![vid_click.clone()];
                                        }
                                    });
                                }
                            >
                                <span class="version-label">{version.label.clone()}</span>
                                <span class="version-time">{version.timestamp.clone()}</span>
                            </div>
                        }
                    }
                />
            </div>
            <Show when=move || selected.get().len() == 2>
                <div class="diff-result">
                    <div class="inspector-title">"Structural Diff"</div>
                    <pre class="diff-report">
                        {move || {
                            let sel = selected.get();
                            let vers = model.get().versions.clone();
                            let a = vers.iter().find(|v| v.id == sel[0]).map(|v| v.doc_json.clone()).unwrap_or_default();
                            let b = vers.iter().find(|v| v.id == sel[1]).map(|v| v.doc_json.clone()).unwrap_or_default();
                            valoric::gen::diff_documents_str(&a, &b)
                        }}
                    </pre>
                </div>
            </Show>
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