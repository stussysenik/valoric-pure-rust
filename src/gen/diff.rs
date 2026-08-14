//! Diffing — compare document versions.

/// Compute a human-readable diff between two document states.
pub fn diff_documents(a: &str, b: &str) -> String {
    format!("Diff:\n{}\n---\n{}", a, b)
}
