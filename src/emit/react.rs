//! The React target — a JSX component [`super::Target`] impl.
//!
//! Emits a self-contained React component (JSX + hooks) from the IR. Stacks
//! become `<div>` with flex layout, state cells become `useState` hooks, handlers
//! become callback functions, each-loops become `.map()` calls, and screens
//! become conditional rendering.
//!
//! Output is a valid `.jsx` / `.tsx` file you can drop into any React project.
//!
//! Same IR → HTML, WGSL, three.js, or React. The kernel does not know which.

use crate::emit::{FileParts, Target, Unit};
use crate::scale::Style;
use crate::ir::{self, Bin, CellId, Dir, Fn, NodeId, Path, Pred, Role, SpaceRank, Ty, Val};

/// React output target. Emits a functional component with hooks.
pub struct ReactTarget {
    /// Top-level state hook declarations.
    pub hooks: Vec<String>,
    /// Handler function declarations.
    pub handlers: Vec<String>,
    /// Warnings collected during the walk.
    pub warnings: Vec<String>,
}

impl ReactTarget {
    /// Create a fresh React target.
    pub fn new() -> Self {
        Self {
            hooks: Vec::new(),
            handlers: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Cell id → React state variable name.
    fn state_name(id: &CellId) -> String {
        format!("_{}", id.0.replace('-', "_"))
    }

    /// Node id → JSX variable name.
    #[allow(dead_code)]
    fn var_name(id: &NodeId) -> String {
        format!("n_{}", id.0.replace('-', "_"))
    }

    /// Type step → CSS class suffix for typography.
    fn step_class(step: Option<crate::scale::TypeStep>) -> String {
        let s = step.unwrap_or(crate::scale::TypeStep::Ts0);
        let name = crate::scale::step_name(s);
        format!("ts-{}", name.trim_start_matches("ts"))
    }

    /// Space rank → gap class suffix.
    fn rank_gap(rank: SpaceRank) -> String {
        format!("var(--space-{})", ir::rank_name(rank))
    }

    /// Build a style attribute string from a Style.
    fn style_attr(style: &Style) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(step) = style.step {
            parts.push(format!("font-size:var(--type-{});", crate::scale::step_name(step)));
        }
        if let Some(align) = style.align {
            parts.push(format!("text-align:{};", crate::scale::align_name(align)));
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!(" style=\"{{{{{}}}}}\"", parts.join(" "))
        }
    }

    /// Escape for JSX string content.
    fn esc(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    /// JSX-escape for attribute strings.
    fn esc_attr(s: &str) -> String {
        s.replace('&', "&amp;").replace('"', "&quot;")
    }
}

impl Default for ReactTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl Target for ReactTarget {
    fn name(&self) -> &'static str {
        "react"
    }
    fn ext(&self) -> &'static str {
        "jsx"
    }
    fn skin(&self, _name: &str) -> Option<Box<dyn Target>> {
        None
    }

    // --- expression primitives -------------------------------------------
    fn lit(&mut self, v: &Val) -> String {
        match v {
            Val::VInt(i) => i.to_string(),
            Val::VStr(s) => format!("\"{}\"", s.replace('"', "\\\"")),
            Val::VBool(b) => b.to_string(),
            Val::VList(_, _) => "[]".into(),
            Val::VRec(_) => "{}".into(),
        }
    }
    fn read(&mut self, c: &CellId) -> String {
        Self::state_name(c)
    }
    fn field(&mut self, name: &str) -> String {
        format!("item.{name}")
    }
    fn bin(&mut self, op: Bin, l: &str, r: &str) -> String {
        let op_str = match op {
            Bin::BAdd => "+",
            Bin::BSub => "-",
            Bin::BMul => "*",
            Bin::BDiv => "/",
            Bin::BMod => "%",
        };
        format!("({l} {op_str} {r})")
    }
    fn lam(&mut self, f: Fn, of: &str) -> String {
        match f {
            Fn::FCount => format!("{of}.length"),
            Fn::FUpper => format!("{of}.toUpperCase()"),
            Fn::FIdStr => of.to_string(),
            Fn::FShowInt => format!("String({of})"),
            Fn::FShowBool => format!("String({of})"),
            Fn::FReadInt => format!("parseInt({of})"),
            Fn::FProject(field) => format!("{of}.map(i => i.{field})"),
            Fn::FSort(field, ord) => {
                let dir = match ord {
                    ir::Ord::Up => "asc",
                    ir::Ord::Down => "desc",
                };
                format!("[...{of}].sort((a,b) => a.{field} - b.{field} /* {dir} */)")
            }
            Fn::FFilter(p) => format!("{of}.filter(i => i.{} /* filter */)", p.field),
        }
    }
    fn keep(&mut self, p: &Pred, of: &str, to: &str) -> String {
        format!("{of}.filter(i => i.{} == {})", p.field, to)
    }

    // --- state ----------------------------------------------------------
    fn state(&mut self, id: &CellId, _ty: &Ty, init: &Val) -> String {
        let var = Self::state_name(id);
        let init_val = self.lit(init);
        self.hooks.push(format!("const [{}, set_{}] = useState({});", var, var, init_val));
        format!("/* state: {} */", var)
    }
    fn derive(&mut self, id: &CellId, _ty: &Ty, from: &str) -> String {
        let var = Self::state_name(id);
        self.hooks.push(format!("const [{}, set_{}] = useState({});", var, var, from));
        format!("/* derive: {} */", var)
    }
    fn handler(&mut self, name: &str, body: &str, _row: bool) -> String {
        self.handlers.push(format!("const handler_{name} = () => {{\n    {body}\n}};", name = name, body = body));
        format!("handler_{name}", name = name)
    }

    // --- file composition ----------------------------------------------
    fn file(&mut self, parts: FileParts<'_>) -> String {
        let mut out = String::from("// ══ Valoric React — generated component ══\n");
        out.push_str("import React, { useState } from 'react';\n\n");
        out.push_str("export default function ValoricApp() {\n");
        if let Some(header) = parts.header {
            out.push_str(header);
            out.push('\n');
        }
        if !self.hooks.is_empty() {
            out.push_str("  // ── State ──\n");
            for h in &self.hooks {
                out.push_str("  ");
                out.push_str(h);
                out.push('\n');
            }
            out.push('\n');
        }
        if !self.handlers.is_empty() {
            out.push_str("  // ── Handlers ──\n");
            for h in &self.handlers {
                out.push_str("  ");
                out.push_str(h);
                out.push_str("\n\n");
            }
        }
        out.push_str("\n  return (\n");
        if let Some(body) = parts.body {
            out.push_str(body);
        }
        out.push_str("\n  );\n}\n");
        out
    }
    fn tree(&mut self, unit: &str) -> String {
        format!("    <>\n{unit}\n    </>\n", unit = unit)
    }

    // --- structural nodes -----------------------------------------------
    fn stack(
        &mut self,
        _id: &NodeId,
        dir: Dir,
        rank: SpaceRank,
        kids: &[Unit],
        style: &Style,
        _role: Role,
    ) -> String {
        let dir_str = if dir == Dir::DH { "row" } else { "column" };
        let gap = Self::rank_gap(rank);
        let body: String = kids.iter().map(|u| u.body.clone()).collect::<Vec<_>>().join("\n      ");
        let s = Self::style_attr(style);
        format!(
            "      <div className=\"stack stack-{dir_str}\" data-gap=\"{gap}\"{s}>\n      {body}\n      </div>",
            dir_str = dir_str,
            gap = gap,
            s = s,
            body = body,
        )
    }
    fn text(&mut self, _id: &NodeId, body: &str, style: &Style, role: Role) -> String {
        let tag = match role {
            Role::RHead => "h1",
            Role::RSub => "h2",
            Role::RBody => "p",
            Role::RNote => "span",
            Role::RNav => "nav",
            Role::RItem => "div",
            Role::RMedia => "figure",
            Role::RVal => "span",
            Role::RNone => "div",
        };
        let step = Self::step_class(style.step);
        let s = Self::style_attr(style);
        format!(
            "      <{tag} className=\"text {step}\"{s}>{body}</{tag}>",
            tag = tag,
            step = step,
            s = s,
            body = Self::esc(body),
        )
    }
    fn button(
        &mut self,
        _id: &NodeId,
        label: &str,
        on: &str,
        _row: bool,
        style: &Style,
        _role: Role,
    ) -> String {
        let step = Self::step_class(style.step);
        let s = Self::style_attr(style);
        format!(
            "      <button className=\"btn {step}\" onClick={{handler_{on}}}{s}>{label}</button>",
            step = step,
            on = on,
            s = s,
            label = Self::esc(label),
        )
    }
    fn checkout(
        &mut self,
        _id: &NodeId,
        label: &str,
        _list: &CellId,
        style: &Style,
        _role: Role,
    ) -> String {
        let s = Self::style_attr(style);
        format!(
            "      <button className=\"btn btn-checkout\" onClick={{handler_checkout}}{s}>{label}</button>",
            s = s,
            label = Self::esc(label),
        )
    }
    fn input(
        &mut self,
        _id: &NodeId,
        binding: &str,
        placeholder: &str,
        style: &Style,
        _role: Role,
    ) -> String {
        let s = Self::style_attr(style);
        format!(
            "      <input className=\"input\" value={{{binding}}} placeholder=\"{placeholder}\" onChange={{handler_{binding}_change}}{s} />",
            binding = binding,
            placeholder = Self::esc_attr(placeholder),
            s = s,
        )
    }
    fn each(&mut self, _id: &NodeId, src: &str, kid: &str, style: &Style, _role: Role) -> String {
        let s = Self::style_attr(style);
        format!(
            "      {src}.map((item, i) => (\n        <div key={{i}} className=\"each\"{s}>\n      {kid}\n        </div>\n      ))\n",
            src = src,
            kid = kid,
            s = s,
        )
    }
    fn img(&mut self, _id: &NodeId, src: &str, alt: &str, style: &Style, _role: Role) -> String {
        let s = Self::style_attr(style);
        format!(
            "      <img className=\"img\" src=\"{src}\" alt=\"{alt}\"{s} />",
            src = Self::esc_attr(src),
            alt = Self::esc_attr(alt),
            s = s,
        )
    }
    fn grid(
        &mut self,
        _id: &NodeId,
        cols: usize,
        rank: SpaceRank,
        kids: &[Unit],
        style: &Style,
        _role: Role,
    ) -> String {
        let gap = Self::rank_gap(rank);
        let body: String = kids.iter().map(|u| u.body.clone()).collect::<Vec<_>>().join("\n      ");
        let s = Self::style_attr(style);
        format!(
            "      <div className=\"grid\" data-cols=\"{cols}\" data-gap=\"{gap}\"{s}>\n      {body}\n      </div>",
            cols = cols,
            gap = gap,
            s = s,
            body = body,
        )
    }
    fn screen(
        &mut self,
        _id: &NodeId,
        routing: &str,
        kids: &[Unit],
        style: &Style,
    ) -> String {
        let body: String = kids.iter().map(|u| u.body.clone()).collect::<Vec<_>>().join("\n      ");
        let s = Self::style_attr(style);
        format!(
            "      {{({routing}) && (\n      <div className=\"screen\"{s}>\n      {body}\n      </div>\n      )}}\n",
            routing = routing,
            s = s,
            body = body,
        )
    }

    fn compute(&mut self, _id: &NodeId, wg: u32, kids: &[Unit], _style: &Style, _role: Role) -> String {
        let body: String = kids.iter().map(|u| u.body.clone()).collect::<Vec<_>>().join("\n    ");
        format!("    // compute kernel (workgroup={wg})\n    (() => {{\n    {body}\n    }})()\n", wg = wg, body = body)
    }
    fn buffer(&mut self, _id: &NodeId, binding: &CellId, access: crate::ir::BufferAccess, _style: &Style, _role: Role) -> String {
        format!("    // buffer: bind={binding}, access={access:?}")
    }

    // --- actions --------------------------------------------------------
    fn set(&mut self, cell: &CellId, to: &Val) -> String {
        let var = Self::state_name(cell);
        format!("set_{}({})", var, self.lit(to))
    }
    fn toggle(&mut self, p: &Path) -> String {
        let var = Self::state_name(&p.root);
        let v2 = var.clone();
        format!("set_{}(!{})", var, v2)
    }
    fn incr(&mut self, cell: &CellId) -> String {
        let var = Self::state_name(cell);
        let v2 = var.clone();
        format!("set_{}({} + 1)", var, v2)
    }
    fn append(
        &mut self,
        list: &CellId,
        _seq: &CellId,
        row: &[(String, String)],
        _resets: &[(String, String)],
    ) -> String {
        let var = Self::state_name(list);
        let v2 = var.clone();
        let fields = row.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", ");
        format!("set_{}(...[{}, {{{}}}])", var, v2, fields)
    }
    fn drop(&mut self, list: &CellId, key: &str) -> String {
        let var = Self::state_name(list);
        let v2 = var.clone();
        format!("set_{}({}.filter(k => k != \"{}\"))", var, v2, key)
    }
    fn patch(&mut self, p: &Path, to: &Val) -> String {
        let var = Self::state_name(&p.root);
        format!("set_{}({})", var, self.lit(to))
    }
    fn r#move(&mut self, from: &CellId, _to: &CellId, _key: &str, _between: Option<&str>) -> String {
        format!("// move {}", from.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emit::app;
    use crate::ir::*;

    fn sample_app() -> App {
        App {
            v: 0,
            cells: vec![Cell {
                id: CellId("count".into()),
                ty: Ty::TInt,
                init: Some(Val::VInt(0)),
                from: None,
            }],
            edges: vec![],
            root: Node {
                id: NodeId("root".into()),
                k: NodeKind::NStack(
                    Dir::DV,
                    SpaceRank::Page,
                    vec![
                        ChildEntry {
                            id: NodeId("title".into()),
                            pos: "0".into(),
                            k: NodeKind::NText("React".into()),
                            style: Default::default(),
                            role: Role::RHead,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("btn".into()),
                            pos: "1".into(),
                            k: NodeKind::NButton(
                                "click".into(),
                                ActionData::AIncr(CellId("count".into())),
                            ),
                            style: Default::default(),
                            role: Role::RNone,
                            x: None, y: None, w: None, h: None,
                        },
                    ],
                ),
                style: Default::default(),
                role: Role::RNone,
            },
            clock: None,
        }
    }

    #[test]
    fn react_emits_jsx() {
        let doc = sample_app();
        let mut target = ReactTarget::new();
        let output = app(&doc, &mut target);
        assert!(output.contains("useState"), "should use hooks: {}", output);
        assert!(output.contains("ValoricApp"), "should export component: {}", output);
        assert!(output.contains("className"), "should use className: {}", output);
    }
}
