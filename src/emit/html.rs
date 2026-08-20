//! The HTML target — a concrete [`super::Target`] impl.
//!
//! This is the compiler's primary output seam. Every IR document flows through
//! the shared `emit::app` walk; this target spells the HTML. The same walk can
//! drive React, Vue, Svelte, or WGSL targets — only the trait impl changes.
//!
//! Emitted HTML is token-aware: it writes `var(--space-*)`, semantic roles, and
//! type-step classes that the design system's CSS resolves. No inline pixel
//! values leak, so a document re-skinned is a different [`super::Target`] impl,
//! not a different IR.

use crate::emit::{FileParts, Target, Unit};
use crate::scale::{ColorRole, Style};
use crate::ir::{self, Bin, CellId, Dir, Fn, NodeId, Path, Pred, Role, SpaceRank, Ty, Val};

/// HTML output target. Accumulates CSS custom-property references and emits
/// token-driven markup.
pub struct HtmlTarget {
    /// Warnings collected during the walk (e.g. features with no HTML spelling).
    pub warnings: Vec<String>,
}

impl HtmlTarget {
    /// Create a fresh HTML target.
    pub fn new() -> Self {
        Self { warnings: Vec::new() }
    }

    /// Map a type-step to a CSS font-size class suffix.
    fn step_class(step: Option<crate::scale::TypeStep>) -> String {
        let s = step.unwrap_or(crate::scale::TypeStep::Ts0);
        let name = crate::scale::step_name(s);
        format!("ts-{}", name.trim_start_matches("ts"))
    }

    /// Map a space-rank to a CSS gap variable suffix.
    fn rank_gap(rank: SpaceRank) -> String {
        format!("var(--space-{})", ir::rank_name(rank))
    }

    /// Resolve a paint (color role) to a CSS foreground-color var.
    fn paint_color(paint: Option<&crate::scale::Paint>) -> String {
        match paint {
            Some(crate::scale::Paint::PRole(ColorRole::CrGrammar)) => {
                "var(--semantic-grammar)".into()
            }
            Some(crate::scale::Paint::PRole(ColorRole::CrGrammarSoft)) => {
                "var(--semantic-grammar-soft)".into()
            }
            Some(crate::scale::Paint::PRole(_)) => "var(--semantic-text-primary)".into(),
            _ => String::new(),
        }
    }

    /// Build the inline style from a `Style` algebra value.
    fn style_attr(style: &Style) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(step) = style.step {
            parts.push(format!("font-size:var(--type-{});", crate::scale::step_name(step)));
        }
        let fg = Self::paint_color(style.fg.as_ref());
        if !fg.is_empty() {
            parts.push(format!("color:{};", fg));
        }
        if let Some(align) = style.align {
            parts.push(format!("text-align:{};", crate::scale::align_name(align)));
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!(" style=\"{}\"", parts.join(" "))
        }
    }

    /// Role → semantic tag + wire class.
    fn role_wire(role: Role) -> (&'static str, &'static str) {
        match role {
            Role::RHead => ("h1", "wire-head"),
            Role::RSub => ("h2", "wire-sub"),
            Role::RBody => ("p", "wire-body"),
            Role::RNote => ("span", "wire-note"),
            Role::RNav => ("nav", "wire-nav"),
            Role::RItem => ("div", "wire-item"),
            Role::RMedia => ("figure", "wire-media"),
            Role::RVal => ("span", "wire-val"),
            Role::RNone => ("div", ""),
        }
    }

    /// Render a `Path` (cell + step chain) as a dotted accessor string.
    fn path_str(p: &Path) -> String {
        let mut out = p.root.to_string();
        for step in &p.steps {
            match step {
                ir::Step::PKey(k) => out.push_str(&format!("[{}]", k)),
                ir::Step::PField(f) => out.push_str(&format!(".{}", f)),
                ir::Step::PRow => out.push_str(".row"),
            };
        }
        out
    }

    fn esc(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }

    fn handler_name(id: &NodeId) -> String {
        "on_".to_string() + &id.0.replace('-', "_")
    }

}

impl Default for HtmlTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl Target for HtmlTarget {
    fn name(&self) -> &'static str {
        "html"
    }
    fn ext(&self) -> &'static str {
        "html"
    }
    fn skin(&self, name: &str) -> Option<Box<dyn Target>> {
        let _ = name;
        None
    }

    fn lit(&mut self, v: &Val) -> String {
        Self::esc(&match v {
            Val::VInt(i) => i.to_string(),
            Val::VStr(s) => format!("\"{}\"", s),
            Val::VBool(b) => b.to_string(),
            Val::VList(_, _) => "[]".into(),
            Val::VRec(_) => "{}".into(),
        })
    }
    fn read(&mut self, c: &CellId) -> String {
        format!("${}", c)
    }
    fn field(&mut self, name: &str) -> String {
        format!("item.{}", name)
    }
    fn bin(&mut self, op: Bin, l: &str, r: &str) -> String {
        format!("({} {} {})", l, ir::bin_name(op), r)
    }
    fn lam(&mut self, f: Fn, of: &str) -> String {
        format!("({}, {})", ir::fn_name(&f), of)
    }
    fn keep(&mut self, p: &Pred, of: &str, to: &str) -> String {
        format!("(keep {} {} {})", p.field, of, to)
    }

    fn state(&mut self, id: &CellId, ty: &Ty, init: &Val) -> String {
        format!(
            "state {id} : {ty:?} = {}",
            self.lit(init)
        )
    }
    fn derive(&mut self, id: &CellId, ty: &Ty, from: &str) -> String {
        format!("derive {id} : {ty:?} = {from}")
    }

    fn handler(&mut self, name: &str, body: &str, _row: bool) -> String {
        format!("handler {name}({body})")
    }

    fn file(&mut self, parts: FileParts<'_>) -> String {
        let mut out = String::from("<!doctype html>\n<html lang=\"en\"><head><meta charset=\"UTF-8\">\n");
        if let Some(header) = parts.header {
            out.push_str(header);
            out.push('\n');
        }
        if let Some(css) = parts.css {
            out.push_str("<style>\n");
            out.push_str(css);
            out.push_str("\n</style>\n");
        }
        out.push_str("</head><body>\n");
        if let Some(body) = parts.body {
            out.push_str(body);
            out.push('\n');
        }
        out.push_str("</body></html>\n");
        out
    }

    fn tree(&mut self, unit: &str) -> String {
        unit.into()
    }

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
        let body: String = kids.iter().map(|u| u.body.clone()).collect();
        let s = Self::style_attr(style);
        format!("<div class=\"stack stack-{dir_str}\"{s} data-gap=\"{gap}\">{body}</div>")
    }

    fn text(&mut self, _id: &NodeId, body: &str, style: &Style, role: Role) -> String {
        let (tag, wire) = Self::role_wire(role);
        let cls = if wire.is_empty() {
            "text".to_string()
        } else {
            format!("text {wire}")
        };
        let step = Self::step_class(style.step);
        let s = Self::style_attr(style);
        format!("<{tag} class=\"{cls} {step}\"{s}>{}</{tag}>", Self::esc(body))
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
            "<button class=\"btn {step}\" data-on=\"{on}\"{s}>{}</button>",
            Self::esc(label)
        )
    }

    fn checkout(&mut self, _id: &NodeId, label: &str, _list: &CellId, style: &Style, _role: Role) -> String {
        let on = Self::handler_name(_id);
        let s = Self::style_attr(style);
        format!(
            "<button class=\"btn btn-checkout\" data-on=\"{on}\"{s}>{}</button>",
            Self::esc(label)
        )
    }

    fn input(&mut self, _id: &NodeId, binding: &str, placeholder: &str, style: &Style, _role: Role) -> String {
        let s = Self::style_attr(style);
        format!(
            "<input class=\"input\" data-bind=\"{binding}\" placeholder=\"{}\"{s} />",
            Self::esc(placeholder)
        )
    }

    fn each(&mut self, _id: &NodeId, src: &str, kid: &str, style: &Style, _role: Role) -> String {
        let s = Self::style_attr(style);
        format!("<div class=\"each\" data-src=\"{src}\"{s}>{kid}</div>")
    }

    fn img(&mut self, _id: &NodeId, src: &str, alt: &str, style: &Style, _role: Role) -> String {
        let s = Self::style_attr(style);
        format!("<img class=\"img\" src=\"{}\" alt=\"{}\"{s} />", Self::esc(src), Self::esc(alt))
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
        let body: String = kids.iter().map(|u| u.body.clone()).collect();
        let s = Self::style_attr(style);
        format!("<div class=\"grid\"{s} data-cols=\"{cols}\" data-gap=\"{gap}\">{body}</div>")
    }

    fn screen(&mut self, _id: &NodeId, routing: &str, kids: &[Unit], style: &Style) -> String {
        let body: String = kids.iter().map(|u| u.body.clone()).collect();
        let s = Self::style_attr(style);
        format!("<div class=\"screen\" data-route=\"{routing}\"{s}>{body}</div>")
    }
    fn compute(&mut self, _id: &NodeId, wg: u32, kids: &[Unit], style: &Style, _role: Role) -> String {
        let body: String = kids.iter().map(|u| u.body.clone()).collect();
        let s = Self::style_attr(style);
        format!("<div class=\"compute\" data-workgroup=\"{wg}\"{s}>{body}</div>")
    }
    fn buffer(&mut self, _id: &NodeId, binding: &CellId, access: crate::ir::BufferAccess, style: &Style, _role: Role) -> String {
        let s = Self::style_attr(style);
        format!("<div class=\"buffer\" data-binding=\"{binding}\" data-access=\"{access:?}\"{s}></div>")
    }

    fn set(&mut self, cell: &CellId, to: &Val) -> String {
        format!("{cell} = {}", self.lit(to))
    }
    fn toggle(&mut self, p: &Path) -> String {
        format!("toggle {}", Self::path_str(p))
    }
    fn incr(&mut self, cell: &CellId) -> String {
        format!("{cell} += 1")
    }
    fn append(
        &mut self,
        list: &CellId,
        seq: &CellId,
        row: &[(String, String)],
        resets: &[(String, String)],
    ) -> String {
        let fields = row
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        let rs = resets
            .iter()
            .map(|(k, v)| format!("{k} <- {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("append {list}[{seq}] <- {{{fields}}}; reset {rs}")
    }
    fn drop(&mut self, list: &CellId, key: &str) -> String {
        format!("drop {list}[{key}]")
    }
    fn patch(&mut self, p: &Path, to: &Val) -> String {
        format!("patch {} = {}", Self::path_str(p), self.lit(to))
    }
    fn r#move(&mut self, from: &CellId, to: &CellId, key: &str, between: Option<&str>) -> String {
        match between {
            Some(b) => format!("move {from}[{key}] -> {to}[{b}]"),
            None => format!("move {from}[{key}] -> {to}"),
        }
    }
}
