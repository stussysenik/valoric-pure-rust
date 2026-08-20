//! The three.js target — a WebGL scene [`super::Target`] impl.
//!
//! Emits a self-contained three.js scene (ES module) from the IR. Stacks
//! become `THREE.Group`s, grids become positioned meshes, buttons become
//! clickable raycast targets, and each-loops become instanced rendering.
//! The output is a single `.js` file you can `import` in any web project.
//!
//! Same IR → HTML, WGSL, or three.js. The kernel does not know which.
//!
//! Output structure:
//!   import * as THREE from 'three';
//!   const cells = {};
//!   // state bindings
//!   cells["title"] = "hello";
//!   // scene tree
//!   const n_root = new THREE.Group();
//!   const n_title = makeText("hello", ...);
//!   n_root.add(n_title);
//!   scene.add(n_root);
//!   // handlers
//!   function handler_on_click() { ... }
//!   export { scene, cells };

use crate::emit::{FileParts, Target, Unit};
use crate::scale::Style;
use crate::ir::{self, Bin, CellId, Dir, Fn, NodeId, Path, Pred, Role, SpaceRank, Ty, Val};

/// three.js output target. Emits an ES module that renders a scene.
pub struct ThreeJsTarget {
    /// Top-level statements (scene tree + state).
    pub statements: Vec<String>,
    /// Event handler functions.
    pub handlers: Vec<String>,
    /// Warnings collected during the walk.
    pub warnings: Vec<String>,
}

impl ThreeJsTarget {
    /// Create a fresh three.js target.
    pub fn new() -> Self {
        Self {
            statements: Vec::new(),
            handlers: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Node id → JS-safe variable name.
    fn var_name(id: &NodeId) -> String {
        format!("n_{}", id.0.replace('-', "_"))
    }

    /// Space rank → approximate world units for layout.
    fn rank_units(rank: SpaceRank) -> f64 {
        match rank {
            SpaceRank::Micro => 0.02,
            SpaceRank::Inline => 0.05,
            SpaceRank::Within => 0.15,
            SpaceRank::GroupPad => 0.3,
            SpaceRank::Between => 0.5,
            SpaceRank::Sections => 1.0,
            SpaceRank::Page => 2.0,
        }
    }

    /// Convert a paint to a hex color string for three.js material.
    fn paint_hex(style: &Style) -> String {
        if let Some(p) = &style.fg {
            match p {
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrGolem) => "0x7c6ff7".into(),
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrGolemSoft) => "0x9b94ff".into(),
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrAlive) => "0x34d399".into(),
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrRefusal) => "0xf87171".into(),
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrTextPrimary) => "0xe4e4ef".into(),
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar) => "0x6b6b8a".into(),
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammarSoft) => "0x8a8aa8".into(),
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrSurfaceDesk) => "0x0c0c14".into(),
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrAliveSoft) => "0x6ee7b7".into(),
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrRefusalSoft) => "0xfca5a5".into(),
                crate::scale::Paint::PPaper(tone) => match tone {
                    crate::scale::PaperTone::Pa0 => "0x08080f".into(),
                    crate::scale::PaperTone::Pa10 => "0x101019".into(),
                    crate::scale::PaperTone::Pa20 => "0x181826".into(),
                    crate::scale::PaperTone::Pa30 => "0x222233".into(),
                    crate::scale::PaperTone::Pa40 => "0x2e2e44".into(),
                    crate::scale::PaperTone::Pa50 => "0x3d3d58".into(),
                },
                _ => "0x444444".into(),
            }
        } else {
            "0x222233".into()
        }
    }

    /// Type step → approximate font size in world units.
    fn step_size(step: Option<crate::scale::TypeStep>) -> f64 {
        match step {
            Some(crate::scale::TypeStep::TsM2) => 0.04,
            Some(crate::scale::TypeStep::TsM1) => 0.05,
            Some(crate::scale::TypeStep::Ts0) => 0.06,
            Some(crate::scale::TypeStep::Ts1) => 0.07,
            Some(crate::scale::TypeStep::Ts2) => 0.08,
            Some(crate::scale::TypeStep::Ts3) => 0.10,
            Some(crate::scale::TypeStep::Ts4) => 0.14,
            Some(crate::scale::TypeStep::Ts5) => 0.20,
            Some(crate::scale::TypeStep::Ts6) => 0.30,
            Some(crate::scale::TypeStep::Ts7) => 0.45,
            _ => 0.08,
        }
    }

    /// Push a top-level statement and return the variable name for referencing.
    fn stmt(&mut self, decl: String, var: &str) -> String {
        self.statements.push(decl);
        var.to_string()
    }
}

impl Default for ThreeJsTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl Target for ThreeJsTarget {
    fn name(&self) -> &'static str {
        "threejs"
    }
    fn ext(&self) -> &'static str {
        "js"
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
        format!("cells.{}", c.0.replace('-', "_"))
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
                format!("{of}.sort((a,b) => a.{field} - b.{field} /* {dir} */)")
            }
            Fn::FFilter(p) => format!("{of}.filter(i => i.{} /* filter */)", p.field),
        }
    }
    fn keep(&mut self, p: &Pred, of: &str, to: &str) -> String {
        format!("{of}.filter(i => i.{} == {})", p.field, to)
    }

    // --- state ----------------------------------------------------------
    fn state(&mut self, id: &CellId, _ty: &Ty, init: &Val) -> String {
        format!("cells[\"{}\"] = {};", id.0, self.lit(init))
    }
    fn derive(&mut self, id: &CellId, _ty: &Ty, from: &str) -> String {
        format!("cells[\"{}\"] = {};", id.0, from)
    }
    fn handler(&mut self, name: &str, body: &str, _row: bool) -> String {
        format!("function handler_{name}() {{\n    {body}\n}}")
    }

    // --- file composition ----------------------------------------------
    fn file(&mut self, parts: FileParts<'_>) -> String {
        let mut out = String::from("// ══ Valoric three.js — generated scene ══\n");
        out.push_str("import * as THREE from 'three';\n\n");
        if let Some(header) = parts.header {
            out.push_str(header);
            out.push('\n');
        }
        out.push_str("const cells = {};\n");
        out.push_str("const scene = new THREE.Scene();\n\n");
        if let Some(body) = parts.body {
            out.push_str(body);
            out.push('\n');
        }
        if !self.statements.is_empty() {
            out.push_str("\n// ── Scene tree ──\n");
            for s in &self.statements {
                out.push_str(s);
                out.push('\n');
            }
        }
        if !self.handlers.is_empty() {
            out.push_str("\n// ── Handlers ──\n");
            for h in &self.handlers {
                out.push_str(h);
                out.push_str("\n\n");
            }
        }
        out.push_str("\nexport { scene, cells };\n");
        out
    }
    fn tree(&mut self, unit: &str) -> String {
        format!("scene.add(\n{unit}\n);")
    }

    // --- structural nodes -----------------------------------------------
    fn stack(
        &mut self,
        id: &NodeId,
        dir: Dir,
        rank: SpaceRank,
        kids: &[Unit],
        _style: &Style,
        _role: Role,
    ) -> String {
        let var = Self::var_name(id);
        let gap = Self::rank_units(rank);
        let var_kids: Vec<String> = kids.iter().map(|u| u.body.clone()).collect();
        let mut decl = format!("const {var} = new THREE.Group();\n", var = var);
        for vk in &var_kids {
            decl.push_str(&format!("{var}.add({vk});\n", var = var, vk = vk));
        }
        if dir == Dir::DH {
            decl.push_str(&format!("layoutRow({var}, {gap});\n", var = var, gap = gap));
        } else {
            decl.push_str(&format!("layoutColumn({var}, {gap});\n", var = var, gap = gap));
        }
        self.stmt(decl, &var)
    }
    fn text(&mut self, id: &NodeId, body: &str, style: &Style, _role: Role) -> String {
        let var = Self::var_name(id);
        let color = Self::paint_hex(style);
        let size = Self::step_size(style.step);
        let decl = format!(
            "const {var} = makeText(\"{}\", {{ color: {color}, size: {size} }});",
            body.replace('"', "\\\""),
            var = var,
            color = color,
            size = size,
        );
        self.stmt(decl, &var)
    }
    fn button(
        &mut self,
        id: &NodeId,
        label: &str,
        on: &str,
        _row: bool,
        style: &Style,
        _role: Role,
    ) -> String {
        let var = Self::var_name(id);
        let color = Self::paint_hex(style);
        let decl = format!(
            "const {var} = makeButton(\"{label}\", {{ color: {color}, onClick: on_{on} }});",
            var = var,
            label = label.replace('"', "\\\""),
            on = on,
            color = color,
        );
        self.handlers.push(format!("function on_{on}() {{ /* \"{label}\" */ }}", on = on, label = label));
        self.stmt(decl, &var)
    }
    fn checkout(
        &mut self,
        _id: &NodeId,
        label: &str,
        _list: &CellId,
        _style: &Style,
        _role: Role,
    ) -> String {
        String::from("// checkout: \"") + label + "\""
    }
    fn input(
        &mut self,
        id: &NodeId,
        binding: &str,
        placeholder: &str,
        _style: &Style,
        _role: Role,
    ) -> String {
        let var = Self::var_name(id);
        let decl = format!(
            "const {var} = makeInput({{ bind: \"{binding}\", placeholder: \"{placeholder}\" }});",
            var = var,
            binding = binding,
            placeholder = placeholder,
        );
        self.stmt(decl, &var)
    }
    fn each(&mut self, _id: &NodeId, src: &str, kid: &str, _style: &Style, _role: Role) -> String {
        format!("{src}.map((item, i) => {{\n    const inst = cloneNode(`{kid}`);\n    inst.position.x = i * 1.5;\n    return inst;\n}})", src = src, kid = kid.replace('`', "\\`"))
    }
    fn img(&mut self, id: &NodeId, src: &str, alt: &str, _style: &Style, _role: Role) -> String {
        let var = Self::var_name(id);
        let decl = format!("const {var} = makeSprite(\"{src}\", \"{alt}\");", var = var, src = src, alt = alt);
        self.stmt(decl, &var)
    }
    fn grid(
        &mut self,
        id: &NodeId,
        cols: usize,
        rank: SpaceRank,
        kids: &[Unit],
        _style: &Style,
        _role: Role,
    ) -> String {
        let var = Self::var_name(id);
        let gap = Self::rank_units(rank);
        let var_kids: Vec<String> = kids.iter().map(|u| u.body.clone()).collect();
        let mut decl = format!("const {var} = new THREE.Group();\n", var = var);
        for vk in &var_kids {
            decl.push_str(&format!("{var}.add({vk});\n", var = var, vk = vk));
        }
        decl.push_str(&format!("layoutGrid({var}, {cols}, {gap});\n", var = var, cols = cols, gap = gap));
        self.stmt(decl, &var)
    }
    fn screen(
        &mut self,
        id: &NodeId,
        routing: &str,
        kids: &[Unit],
        _style: &Style,
    ) -> String {
        let var = Self::var_name(id);
        let var_kids: Vec<String> = kids.iter().map(|u| u.body.clone()).collect();
        let mut decl = format!("const {var} = new THREE.Group();\n", var = var);
        for vk in &var_kids {
            decl.push_str(&format!("{var}.add({vk});\n", var = var, vk = vk));
        }
        decl.push_str(&format!("{var}.visible = (route === \"{routing}\");\n", var = var, routing = routing));
        self.stmt(decl, &var)
    }

    fn compute(&mut self, id: &NodeId, wg: u32, kids: &[Unit], _style: &Style, _role: Role) -> String {
        let var = Self::var_name(id);
        let var_kids: Vec<String> = kids.iter().map(|u| u.body.clone()).collect();
        let mut decl = format!("// compute kernel (workgroup={wg})\nconst {var} = {{\n");
        for vk in &var_kids {
            decl.push_str(&format!("  add: {vk},\n"));
        }
        decl.push_str("};");
        self.stmt(decl, &var)
    }
    fn buffer(&mut self, _id: &NodeId, binding: &CellId, access: crate::ir::BufferAccess, _style: &Style, _role: Role) -> String {
        let access_str = match access {
            crate::ir::BufferAccess::Read => "read",
            crate::ir::BufferAccess::ReadWrite => "read_write",
            crate::ir::BufferAccess::Uniform => "uniform",
        };
        format!("// buffer: bind={binding}, access={access_str}")
    }

    // --- actions --------------------------------------------------------
    fn set(&mut self, cell: &CellId, to: &Val) -> String {
        format!("cells[\"{}\"] = {}", cell.0, self.lit(to))
    }
    fn toggle(&mut self, p: &Path) -> String {
        format!("cells[\"{}\"] = !cells[\"{}\"]", p.root.0, p.root.0)
    }
    fn incr(&mut self, cell: &CellId) -> String {
        format!("cells[\"{}\"]++", cell.0)
    }
    fn append(
        &mut self,
        list: &CellId,
        _seq: &CellId,
        row: &[(String, String)],
        _resets: &[(String, String)],
    ) -> String {
        let fields = row.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", ");
        format!("cells[\"{}\"].push({{{}}})", list.0, fields)
    }
    fn drop(&mut self, list: &CellId, key: &str) -> String {
        format!("cells[\"{}\"] = cells[\"{}\"].filter(k => k != \"{}\")", list.0, list.0, key)
    }
    fn patch(&mut self, p: &Path, to: &Val) -> String {
        format!("cells[\"{}\"] = {}", p.root.0, self.lit(to))
    }
    fn r#move(&mut self, from: &CellId, to: &CellId, key: &str, _between: Option<&str>) -> String {
        format!("// move cells[\"{}\"][\"{}\"] -> cells[\"{}\"]", from.0, key, to.0)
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
            cells: vec![],
            edges: vec![],
            root: Node {
                id: NodeId("root".into()),
                k: NodeKind::NStack(
                    Dir::DV,
                    SpaceRank::Page,
                    vec![ChildEntry {
                        id: NodeId("t".into()),
                        pos: "0".into(),
                        k: NodeKind::NText("3d".into()),
                        style: Default::default(),
                        role: Role::RNone,
                        x: None,
                        y: None,
                        w: None,
                        h: None,
                    }],
                ),
                style: Default::default(),
                role: Role::RNone,
            },
            clock: None,
        }
    }

    #[test]
    fn threejs_emits_scene() {
        let doc = sample_app();
        let mut target = ThreeJsTarget::new();
        let output = app(&doc, &mut target);
        assert!(output.contains("THREE"), "should reference THREE: {}", output);
        assert!(output.contains("scene"), "should reference scene: {}", output);
    }
}
