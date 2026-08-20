//! Diffing — compare document versions through their canonical form.
//!
//! Two documents are equal iff their canonical bytes are equal (see
//! `canonical`). A diff walks both canonical `Value` trees in parallel and
//! reports the JSON-pointer path of every change. Because the comparison runs
//! on canonical form, key order and whitespace never produce a false diff —
//! the diff is a function of the data, exactly the property that makes the
//! ledger deterministic.

use crate::canonical::{self, Value};
use crate::ir::App;

/// A single structural difference between two documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Diff {
    /// A path present in `a` but missing from `b`.
    Removed(String),
    /// A path present in `b` but missing from `a`.
    Added(String),
    /// A path whose value changed from `a` to `b`.
    Changed(String),
}

/// A computed diff with a human-readable summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffResult {
    pub diffs: Vec<Diff>,
}

impl DiffResult {
    /// True when the documents are byte-identical in canonical form.
    pub fn is_empty(&self) -> bool {
        self.diffs.is_empty()
    }

    /// Total number of structural changes.
    pub fn len(&self) -> usize {
        self.diffs.len()
    }

    /// Render the diff as a compact, human-readable report.
    pub fn report(&self) -> String {
        if self.diffs.is_empty() {
            return "No changes — documents are identical.".into();
        }
        let mut lines: Vec<String> = vec![format!("{} change(s):", self.diffs.len())];
        for d in &self.diffs {
            match d {
                Diff::Added(p) => lines.push(format!("  + {p}")),
                Diff::Removed(p) => lines.push(format!("  - {p}")),
                Diff::Changed(p) => lines.push(format!("  ~ {p}")),
            }
        }
        lines.join("\n")
    }
}

/// Diff two IR documents. Each is converted to its canonical `Value` form and
/// compared structurally; the result is deterministic for equal data.
pub fn diff_documents(a: &App, b: &App) -> DiffResult {
    let va = app_to_value(a);
    let vb = app_to_value(b);
    let diffs = diff_values("", &va, &vb);
    DiffResult { diffs }
}

/// Backwards-compatible string diff (kept for the GUI's chat fallback).
pub fn diff_documents_str(a: &str, b: &str) -> String {
    let va: Value = match canonical::parse(a) {
        Ok(v) => v,
        Err(_) => return format!("Diff (raw):\n{a}\n---\n{b}"),
    };
    let vb: Value = match canonical::parse(b) {
        Ok(v) => v,
        Err(_) => return format!("Diff (raw):\n{a}\n---\n{b}"),
    };
    let diffs = diff_values("", &va, &vb);
    DiffResult { diffs }.report()
}

// --- canonical conversion ---------------------------------------------------

/// Convert an `App` into a canonical `Value` for comparison. The shape mirrors
/// the IR: a record with `version`, `cells`, `edges`, and `root`.
pub fn app_to_value(app: &App) -> Value {
    Value::Object(
        vec![
            ("version".to_string(), Value::Int(app.v)),
            ("cells".to_string(), cells_to_value(&app.cells)),
            ("edges".to_string(), edges_to_value(&app.edges)),
            ("root".to_string(), node_to_value(&app.root)),
        ]
        .into_iter()
        .collect(),
    )
}

fn cells_to_value(cells: &[crate::ir::Cell]) -> Value {
    Value::Array(cells.iter().map(cell_to_value).collect())
}

fn cell_to_value(c: &crate::ir::Cell) -> Value {
    let mut m: Vec<(String, Value)> = vec![("id".to_string(), Value::String(c.id.to_string()))];
    m.push(("type".to_string(), Value::String(format!("{:?}", c.ty))));
    if let Some(init) = &c.init {
        m.push(("init".to_string(), val_to_value(init)));
    }
    Value::Object(m.into_iter().collect())
}

fn edges_to_value(edges: &[crate::ir::EdgeData]) -> Value {
    Value::Array(edges.iter().map(|e| Value::String(format!("{:?}", e))).collect())
}

fn node_to_value(n: &crate::ir::Node) -> Value {
    let mut m: Vec<(String, Value)> = vec![
        ("id".to_string(), Value::String(n.id.to_string())),
        ("kind".to_string(), Value::String(node_kind_name(&n.k).to_string())),
    ];
    if n.role != crate::ir::Role::RNone {
        m.push(("role".to_string(), Value::String(role_name(n.role).to_string())));
    }
    m.push(("children".to_string(), children_to_value(&node_children(&n.k))));
    Value::Object(m.into_iter().collect())
}

/// Extract the direct children of a node kind (stacks/grids/screens carry them;
/// leaves carry none).
fn node_children(k: &crate::ir::NodeKind) -> Vec<&crate::ir::ChildEntry> {
    match k {
        crate::ir::NodeKind::NStack(_, _, kids)
        | crate::ir::NodeKind::NGrid(_, _, kids)
        | crate::ir::NodeKind::NScreen(_, kids)
        | crate::ir::NodeKind::NEach(_, kids)
        | crate::ir::NodeKind::NCompute(_, kids) => kids.iter().collect(),
        _ => vec![],
    }
}

fn children_to_value(kids: &[&crate::ir::ChildEntry]) -> Value {
    Value::Array(kids.iter().map(|c| child_to_value(c)).collect())
}

fn child_to_value(c: &crate::ir::ChildEntry) -> Value {
    let mut m: Vec<(String, Value)> = vec![
        ("id".to_string(), Value::String(c.id.to_string())),
        ("kind".to_string(), Value::String(node_kind_name(&c.k).to_string())),
    ];
    if c.role != crate::ir::Role::RNone {
        m.push(("role".to_string(), Value::String(role_name(c.role).to_string())));
    }
    m.push(("children".to_string(), children_to_value(&node_children(&c.k))));
    Value::Object(m.into_iter().collect())
}

fn val_to_value(v: &crate::ir::Val) -> Value {
    use crate::ir::Val::*;
    match v {
        VInt(i) => Value::Int(*i),
        VStr(s) => Value::String(s.clone()),
        VBool(b) => Value::Bool(*b),
        VList(_, vs) => Value::Array(vs.iter().map(val_to_value).collect()),
        VRec(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), val_to_value(v))).collect()),
    }
}

fn node_kind_name(k: &crate::ir::NodeKind) -> &'static str {
    use crate::ir::NodeKind::*;
    match k {
        NStack(_, _, _) => "stack",
        NText(_) => "text",
        NButton(_, _) => "button",
        NInput(_, _) => "input",
        NEach(_, _) => "each",
        NImg(_, _) => "img",
        NGrid(_, _, _) => "grid",
        NScreen(_, _) => "screen",
        NCheckout(_, _) => "checkout",
        NCompute(_, _) => "compute",
        NBuffer(_, _) => "buffer",
    }
}

fn role_name(r: crate::ir::Role) -> &'static str {
    use crate::ir::Role::*;
    match r {
        RHead => "head",
        RSub => "sub",
        RBody => "body",
        RNote => "note",
        RNav => "nav",
        RItem => "item",
        RMedia => "media",
        RVal => "val",
        RNone => "none",
    }
}

// --- structural diff -------------------------------------------------------

/// Recursively diff two canonical values, collecting `Diff`s keyed by a
/// JSON-pointer-ish path. Object keys are compared set-wise; arrays are
/// compared index-wise.
fn diff_values(path: &str, a: &Value, b: &Value) -> Vec<Diff> {
    match (a, b) {
        (Value::Object(ma), Value::Object(mb)) => {
            let mut out = Vec::new();
            let ka: std::collections::HashSet<&str> = ma.keys().map(|k| k.as_str()).collect();
            let kb: std::collections::HashSet<&str> = mb.keys().map(|k| k.as_str()).collect();
            for k in ka.difference(&kb) {
                out.push(Diff::Removed(join_path(path, k)));
            }
            for k in kb.difference(&ka) {
                out.push(Diff::Added(join_path(path, k)));
            }
            for k in ka.intersection(&kb) {
                let child_path = join_path(path, k);
                out.extend(diff_values(&child_path, &ma[*k], &mb[*k]));
            }
            out
        }
        (Value::Array(aa), Value::Array(ab)) => {
            let mut out = Vec::new();
            let len = aa.len().max(ab.len());
            for i in 0..len {
                match (aa.get(i), ab.get(i)) {
                    (Some(x), Some(y)) => out.extend(diff_values(&format!("{path}/{i}"), x, y)),
                    (None, Some(_)) => out.push(Diff::Added(format!("{path}/{i}"))),
                    (Some(_), None) => out.push(Diff::Removed(format!("{path}/{i}"))),
                    (None, None) => {}
                }
            }
            out
        }
        (a, b) if a != b => vec![Diff::Changed(path.to_string())],
        _ => vec![],
    }
}

fn join_path(base: &str, key: &str) -> String {
    if base.is_empty() {
        key.to_string()
    } else {
        format!("{base}/{key}")
    }
}
