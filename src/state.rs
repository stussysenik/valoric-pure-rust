//! TEA (The Elm Architecture) state management for Valoric.
//!
//! Model = signals, Update = actions, View = components.
//! This is the heart of the TEA pattern in Leptos.

use leptos::prelude::*;
use serde::{Deserialize, Serialize};


// Re-export shared types from the library
pub use valoric::types::{GenScope, GenLength, GenStyle, GenSettings};

/// The application model — all state in one place.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Model {
    /// The current document being viewed/edited.
    pub current_doc: Option<DocEntry>,
    /// All documents in the workspace.
    pub docs: Vec<DocEntry>,
    /// Chat history.
    pub chat: Vec<ChatMsg>,
    /// Currently selected panel in the sidebar.
    pub selected_panel: Panel,
    /// The prompt input field.
    pub prompt: String,
    /// Generation settings.
    pub gen_settings: GenSettings,
    /// The selected emit target for generation.
    pub gen_target: String,
    /// Document versions for diffing.
    pub versions: Vec<DocVersion>,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct DocEntry {
    pub id: String,
    pub name: String,
    pub created_at: String,
    /// The generated IR document (serialized as JSON string).
    pub ir_json: String,
    /// The rendered HTML representation.
    pub rendered_html: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ChatMsg {
    pub role: ChatRole,
    pub content: String,
    pub timestamp: String,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub enum ChatRole {
    User,
    Assistant,
    System,
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub enum Panel {
    Documents,
    Chat,
    Inspector,
    History,
}


#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct DocVersion {
    pub id: String,
    pub label: String,
    pub timestamp: String,
    pub doc_json: String,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            current_doc: None,
            docs: vec![],
            chat: vec![],
            selected_panel: Panel::Chat,
            prompt: String::new(),
            gen_settings: GenSettings {
                scope: GenScope::Greenfield,
                length: GenLength::Standard,
                style: GenStyle::Clean,
            },
            gen_target: "html".into(),
            versions: vec![],
        }
    }
}

/// The store — holds the model signal and exposes update actions.
#[derive(Clone, Copy)]
pub struct Store {
    pub model: RwSignal<Model>,
}

impl Store {
    pub fn new() -> Self {
        Self {
            model: RwSignal::new(Model::default()),
        }
    }

    /// Dispatch an action — the Update function in TEA.
    pub fn dispatch(&self, action: Action) {
        let mut model = self.model.get();
        let new_model = update(&mut model, action);
        self.model.set(new_model);
    }
}

/// Actions — the Msg type in TEA.
#[derive(Clone)]
#[allow(dead_code)]
pub enum Action {
    SelectPanel(Panel),
    SetPrompt(String),
    SendPrompt,
    NewDocument,
    OpenDocument(String),
    DeleteDocument(String),
    SetGenScope(GenScope),
    SetGenLength(GenLength),
    SetGenStyle(GenStyle),
    ClearChat,
    AddVersion(String, String),
    DiffVersions(String, String),
}

/// The pure update function — Model + Action -> Model.
fn update(model: &mut Model, action: Action) -> Model {
    match action {
        Action::SelectPanel(panel) => {
            model.selected_panel = panel;
        }
        Action::SetPrompt(prompt) => {
            model.prompt = prompt;
        }
        Action::SendPrompt => {
            if !model.prompt.trim().is_empty() {
                let prompt = model.prompt.clone();
                let settings = model.gen_settings.clone();
                model.chat.push(ChatMsg {
                    role: ChatRole::User,
                    content: prompt.clone(),
                    timestamp: now(),
                });
                // Generate document from prompt
                let ir = valoric::gen::generate_from_prompt(&prompt, &settings);
                let rendered = valoric::gen::render_ir_to_html(&ir);
                let ir_json = serde_json::to_string(&ir).unwrap_or_default();
                let doc_name = format!("Generated: {}", if prompt.len() > 40 { &prompt[..40] } else { &prompt });
                let id = format!("doc_{}", model.docs.len());
                // Snapshot to the append-only ledger before ir_json moves in.
                record_version(&mut model.versions, id.clone(), format!("Generated: {}", doc_name), ir_json.clone());
                let entry = DocEntry {
                    id: id.clone(),
                    name: doc_name.clone(),
                    created_at: now(),
                    ir_json,
                    rendered_html: rendered,
                };
                model.docs.push(entry.clone());
                model.current_doc = Some(entry);
                let edge_desc = if ir.edges.is_empty() {
                    "no data bindings".to_string()
                } else {
                    format!("{} data bindings", ir.edges.len())
                };
                model.chat.push(ChatMsg {
                    role: ChatRole::Assistant,
                    content: format!("Generated document \"{}\" with {} cells and {}. Open it in the viewer.", doc_name, ir.cells.len(), edge_desc),
                    timestamp: now(),
                });
                model.prompt = String::new();
            }
        }
        Action::NewDocument => {
            let id = format!("doc_{}", model.docs.len());
            let ir = valoric::gen::create_blank_doc();
            let rendered = valoric::gen::render_ir_to_html(&ir);
            let ir_json = serde_json::to_string(&ir).unwrap_or_default();
            let ver_label = format!("Untitled {}", model.docs.len() + 1);
            record_version(&mut model.versions, id.clone(), ver_label, ir_json.clone());
            let entry = DocEntry {
                id: id.clone(),
                name: format!("Untitled {}", model.docs.len() + 1),
                created_at: now(),
                ir_json,
                rendered_html: rendered,
            };
            model.docs.push(entry.clone());
            model.current_doc = Some(entry);
        }
        Action::OpenDocument(id) => {
            if let Some(doc) = model.docs.iter().find(|d| d.id == id) {
                model.current_doc = Some(doc.clone());
            }
        }
        Action::DeleteDocument(id) => {
            model.docs.retain(|d| d.id != id);
            if let Some(ref current) = model.current_doc {
                if current.id == id {
                    model.current_doc = model.docs.first().cloned();
                }
            }
        }
        Action::SetGenScope(scope) => {
            model.gen_settings.scope = scope;
        }
        Action::SetGenLength(length) => {
            model.gen_settings.length = length;
        }
        Action::SetGenStyle(style) => {
            model.gen_settings.style = style;
        }
        Action::ClearChat => {
            model.chat.clear();
        }
        Action::AddVersion(id, label) => {
            // Snapshot the current document IR into the append-only ledger.
            if let Some(doc) = model.docs.iter().find(|d| d.id == id) {
                record_version(&mut model.versions, id, label, doc.ir_json.clone());
            }
        }
        Action::DiffVersions(a, b) => {
            // Structural diff through canonical form — deterministic for equal data.
            let a_json = model
                .versions
                .iter()
                .find(|v| v.id == a)
                .map(|v| v.doc_json.clone())
                .unwrap_or_default();
            let b_json = model
                .versions
                .iter()
                .find(|v| v.id == b)
                .map(|v| v.doc_json.clone())
                .unwrap_or_default();
            let report = valoric::gen::diff_documents_str(&a_json, &b_json);
            model.chat.push(ChatMsg {
                role: ChatRole::System,
                content: format!("Diff ({} vs {}):\n{}", a, b, report),
                timestamp: now(),
            });
        }
    }
    model.clone()
}

/// Append a version snapshot to the ledger. Idempotent per (id, label):
/// an existing snapshot with the same id is replaced, so re-generating a
/// document updates its latest version rather than piling up duplicates.
fn record_version(versions: &mut Vec<DocVersion>, id: String, label: String, doc_json: String) {
    if let Some(existing) = versions.iter_mut().find(|v| v.id == id) {
        existing.label = label;
        existing.timestamp = now();
        existing.doc_json = doc_json;
    } else {
        versions.push(DocVersion {
            id,
            label,
            timestamp: now(),
            doc_json,
        });
    }
}

fn now() -> String {
    use web_sys::js_sys;
    let date = js_sys::Date::new_0();
    let secs = date.get_time() / 1000.0;
    let millis = date.get_time() % 1000.0;
    format!("{:.0}.{:03}", secs, millis)
}

/// Provide the store as context.
#[allow(dead_code)]
pub fn provide_store() {
    let store = Store::new();
    provide_context(store);
}

#[allow(dead_code)]
pub fn use_store() -> Store {
    use_context::<Store>().expect("Store not provided")
}
