//! Chat AI panel — prompt input, history, generation trigger.

use leptos::prelude::*;
use crate::state::{Store, Action, Panel, ChatRole, GenScope, GenLength, GenStyle};

#[component]
pub fn ChatPanel() -> impl IntoView {
    let store = use_context::<Store>().expect("Store not provided");
    let model = store.model;

    view! {
        <div class="chat-panel">
            <div class="chat-messages">
                <Show when=move || model.get().chat.is_empty()>
                    <p class="chat-empty">"Ask valoric to generate a document…"</p>
                </Show>
                <For
                    each=move || model.get().chat.clone()
                    key=|msg| format!("{}-{}", msg.timestamp, msg.content)
                    children=move |msg| view! {
                        <div class="chat-message" class:user={msg.role == ChatRole::User} class:assistant={msg.role == ChatRole::Assistant} class:system={msg.role == ChatRole::System}>
                            <span class="chat-message-role">{match msg.role {
                                ChatRole::User => "You",
                                ChatRole::Assistant => "Valoric",
                                ChatRole::System => "System",
                            }}</span>
                            <span class="chat-message-content">{msg.content}</span>
                            <span class="chat-message-time">{msg.timestamp}</span>
                        </div>
                    }
                />
            </div>
            <div class="chat-input-area">
                <div class="gen-settings">
                    <div class="gen-setting">
                        <label class="gen-setting-label">"Scope"</label>
                        <select
                            class="gen-setting-select"
                            on:change=move |ev| {
                                let val = event_target_value(&ev);
                                let scope = match val.as_str() {
                                    "brownfield" => GenScope::Brownfield,
                                    _ => GenScope::Greenfield,
                                };
                                store.dispatch(Action::SetGenScope(scope));
                            }
                        >
                            <option value="greenfield" selected=move || model.get().gen_settings.scope == GenScope::Greenfield>"Greenfield"</option>
                            <option value="brownfield" selected=move || model.get().gen_settings.scope == GenScope::Brownfield>"Brownfield"</option>
                        </select>
                    </div>
                    <div class="gen-setting">
                        <label class="gen-setting-label">"Length"</label>
                        <select
                            class="gen-setting-select"
                            on:change=move |ev| {
                                let val = event_target_value(&ev);
                                let length = match val.as_str() {
                                    "minimal" => GenLength::Minimal,
                                    "detailed" => GenLength::Detailed,
                                    "comprehensive" => GenLength::Comprehensive,
                                    _ => GenLength::Standard,
                                };
                                store.dispatch(Action::SetGenLength(length));
                            }
                        >
                            <option value="minimal" selected=move || model.get().gen_settings.length == GenLength::Minimal>"Minimal"</option>
                            <option value="standard" selected=move || model.get().gen_settings.length == GenLength::Standard>"Standard"</option>
                            <option value="detailed" selected=move || model.get().gen_settings.length == GenLength::Detailed>"Detailed"</option>
                            <option value="comprehensive" selected=move || model.get().gen_settings.length == GenLength::Comprehensive>"Comprehensive"</option>
                        </select>
                    </div>
                    <div class="gen-setting">
                        <label class="gen-setting-label">"Style"</label>
                        <select
                            class="gen-setting-select"
                            on:change=move |ev| {
                                let val = event_target_value(&ev);
                                let style = match val.as_str() {
                                    "professional" => GenStyle::Professional,
                                    "playful" => GenStyle::Playful,
                                    "editorial" => GenStyle::Editorial,
                                    _ => GenStyle::Clean,
                                };
                                store.dispatch(Action::SetGenStyle(style));
                            }
                        >
                            <option value="clean" selected=move || model.get().gen_settings.style == GenStyle::Clean>"Clean"</option>
                            <option value="professional" selected=move || model.get().gen_settings.style == GenStyle::Professional>"Professional"</option>
                            <option value="playful" selected=move || model.get().gen_settings.style == GenStyle::Playful>"Playful"</option>
                            <option value="editorial" selected=move || model.get().gen_settings.style == GenStyle::Editorial>"Editorial"</option>
                        </select>
                    </div>
                </div>
                <div class="chat-input-row">
                    <textarea
                        class="chat-input"
                        placeholder="Describe what you want to build…"
                        prop:value=move || model.get().prompt
                        on:input=move |ev| {
                            store.dispatch(Action::SetPrompt(event_target_value(&ev)));
                        }
                        on:keydown=move |ev| {
                            if ev.key() == "Enter" && !ev.shift_key() {
                                ev.prevent_default();
                                store.dispatch(Action::SendPrompt);
                            }
                        }
                    />
                    <button
                        class="chat-send-btn"
                        on:click=move |_| store.dispatch(Action::SendPrompt)
                        disabled=move || model.get().prompt.trim().is_empty()
                    >
                        "Generate"
                    </button>
                </div>
            </div>
        </div>
    }
}