//! Generation pipeline — greenfield, brownfield, diffing.

pub mod diff;
pub mod generate;

pub use generate::{generate_from_prompt, create_blank_doc, render_ir_to_html};
pub use diff::{diff_documents, diff_documents_str, app_to_value, DiffResult};
