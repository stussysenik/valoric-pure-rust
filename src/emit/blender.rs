//! The Blender target — a Blender Python script [`super::Target`] impl.
//!
//! Emits a self-contained Python script that builds a 3D scene in Blender:
//! stacks become collections, grids become mesh arrays, text becomes text
//! objects, and each-loops become instanced geometry.
//!
//! Run the output script in Blender's text editor or via:
//!   blender --python valoric-out.py
//!
//! Same IR → HTML, WGSL, three.js, React, Unreal, or Blender. The kernel does
//! not know which.

use crate::emit::{FileParts, Target, Unit};
use crate::scale::Style;
use crate::ir::{self, Bin, CellId, Dir, Fn, NodeId, Path, Pred, Role, SpaceRank, Ty, Val};

/// Blender output target. Emits a Python script for Blender 3.x+.
pub struct BlenderTarget {
    /// Top-level script lines.
    pub lines: Vec<String>,
    /// Warnings collected during the walk.
    pub warnings: Vec<String>,
}

impl BlenderTarget {
    /// Create a fresh Blender target.
    pub fn new() -> Self {
        Self {
            lines: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Node id → Python-safe variable name.
    fn var_name(id: &NodeId) -> String {
        format!("n_{}", id.0.replace('-', "_"))
    }

    /// Space rank → Blender world units for spacing.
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

    /// Type step → font size in Blender units.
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

    /// Color role → Blender linear color (0-1 range).
    fn paint_color(style: &Style) -> [f64; 4] {
        let rgb = if let Some(p) = &style.fg {
            match p {
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrGolem) => [0.486, 0.435, 0.969],
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrGolemSoft) => [0.608, 0.580, 1.0],
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrAlive) => [0.204, 0.827, 0.600],
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrRefusal) => [0.973, 0.443, 0.443],
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrTextPrimary) => [0.894, 0.894, 0.937],
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar) => [0.420, 0.420, 0.541],
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammarSoft) => [0.541, 0.541, 0.659],
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrSurfaceDesk) => [0.047, 0.047, 0.078],
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrAliveSoft) => [0.431, 0.906, 0.718],
                crate::scale::Paint::PRole(crate::scale::ColorRole::CrRefusalSoft) => [0.988, 0.647, 0.647],
                _ => [0.267, 0.267, 0.267],
            }
        } else {
            [0.133, 0.133, 0.2]
        };
        [rgb[0], rgb[1], rgb[2], 1.0]
    }

    /// Emit a Blender color tuple.
    fn color_str(c: [f64; 4]) -> String {
        format!("({:.3}, {:.3}, {:.3}, {:.3})", c[0], c[1], c[2], c[3])
    }

    /// Python-escape a string.
    fn esc_py(s: &str) -> String {
        s.replace('\\', "\\\\")
            .replace('\'', "\\'")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    }

    /// Push a script line.
    fn stmt(&mut self, line: String) {
        self.lines.push(line);
    }
}

impl Default for BlenderTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl Target for BlenderTarget {
    fn name(&self) -> &'static str {
        "blender"
    }
    fn ext(&self) -> &'static str {
        "py"
    }
    fn skin(&self, _name: &str) -> Option<Box<dyn Target>> {
        None
    }

    // --- expression primitives -------------------------------------------
    fn lit(&mut self, v: &Val) -> String {
        match v {
            Val::VInt(i) => i.to_string(),
            Val::VStr(s) => format!("\"{}\"", Self::esc_py(s)),
            Val::VBool(b) => if *b { "True" } else { "False" }.into(),
            Val::VList(_, _) => "[]".into(),
            Val::VRec(_) => "{}".into(),
        }
    }
    fn read(&mut self, c: &CellId) -> String {
        format!("cells[\"{}\"]", c.0)
    }
    fn field(&mut self, name: &str) -> String {
        format!("item[\"{}\"]", name)
    }
    fn bin(&mut self, op: Bin, l: &str, r: &str) -> String {
        let op_str = match op {
            Bin::BAdd => "+",
            Bin::BSub => "-",
            Bin::BMul => "*",
            Bin::BDiv => "/",
            Bin::BMod => "%",
        };
        format!("({} {} {})", l, op_str, r)
    }
    fn lam(&mut self, f: Fn, of: &str) -> String {
        match f {
            Fn::FCount => format!("len({})", of),
            Fn::FUpper => format!("{}.upper()", of),
            Fn::FIdStr => of.to_string(),
            Fn::FShowInt => format!("str({})", of),
            Fn::FShowBool => format!("str({})", of),
            Fn::FReadInt => format!("int({})", of),
            Fn::FProject(field) => format!("[i[\"{}\"] for i in {}]", field, of),
            Fn::FSort(field, ord) => {
                let rev = match ord {
                    ir::Ord::Up => "False",
                    ir::Ord::Down => "True",
                };
                format!("sorted({}, key=lambda x: x[\"{}\"], reverse={})", of, field, rev)
            }
            Fn::FFilter(p) => format!("[i for i in {} if i[\"{}\"]]", of, p.field),
        }
    }
    fn keep(&mut self, p: &Pred, of: &str, to: &str) -> String {
        format!("[i for i in {} if i[\"{}\"] == {}]", of, p.field, to)
    }

    // --- state ----------------------------------------------------------
    fn state(&mut self, id: &CellId, _ty: &Ty, init: &Val) -> String {
        let val = self.lit(init);
        self.stmt(format!("cells[\"{}\"] = {}", id.0, val));
        format!("cells[\"{}\"]", id.0)
    }
    fn derive(&mut self, id: &CellId, _ty: &Ty, from: &str) -> String {
        self.stmt(format!("cells[\"{}\"] = {}", id.0, from));
        format!("cells[\"{}\"]", id.0)
    }
    fn handler(&mut self, name: &str, body: &str, _row: bool) -> String {
        self.stmt(format!("def handler_{}():  # {}", name, body.replace('\n', " ")));
        format!("handler_{}", name)
    }

    // --- file composition ----------------------------------------------
    fn file(&mut self, parts: FileParts<'_>) -> String {
        let mut out = String::from("# ══ Valoric Blender — generated scene ══\n");
        out.push_str("# Run in Blender: Text Editor → Open → Run Script\n");
        out.push_str("# Or: blender --python valoric-out.py\n\n");
        out.push_str("import bpy\n");
        out.push_str("import mathutils\n\n");
        if let Some(header) = parts.header {
            out.push_str(header);
            out.push('\n');
        }
        out.push_str("cells = {}\n\n");
        if let Some(body) = parts.body {
            out.push_str(body);
            out.push('\n');
        }
        if !self.lines.is_empty() {
            out.push_str("\n# ── Generated scene ──\n");
            for l in &self.lines {
                out.push_str(l);
                out.push('\n');
            }
        }
        out
    }
    fn tree(&mut self, unit: &str) -> String {
        format!("scene.root.add({})", unit)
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
        let spacing = Self::rank_units(rank);
        let axis = if dir == Dir::DH { "X" } else { "Y" };
        self.stmt(format!("# stack: {}", id.0));
        self.stmt(format!("bpy.ops.object.empty_add(type='PLAIN_AXES')"));
        self.stmt(format!("{} = bpy.context.object", var));
        self.stmt(format!("{}.name = \"{}\"", var, Self::esc_py(&id.0)));
        self.stmt(format!("layout_{}({}, {})", axis, var, spacing));
        for (i, k) in kids.iter().enumerate() {
            let y = k.body.clone();
            self.stmt(format!("{}.children.link(bpy.data.objects[\"{}\"])", var, Self::esc_py(&format!("child_{}_{}", id.0, i))));
            let _ = y;
        }
        var
    }
    fn text(&mut self, id: &NodeId, body: &str, style: &Style, _role: Role) -> String {
        let var = Self::var_name(id);
        let size = Self::step_size(style.step);
        let color = Self::paint_color(style);
        self.stmt(format!("bpy.ops.object.text_add()"));
        self.stmt(format!("{} = bpy.context.object", var));
        self.stmt(format!("{}.name = \"{}\"", var, Self::esc_py(&id.0)));
        self.stmt(format!("{}.data.body = \"{}\"", var, Self::esc_py(body)));
        self.stmt(format!("{}.data.size = {}", var, size));
        self.stmt(format!("{}.data.materials[0].diffuse_color = {}", var, Self::color_str(color)));
        var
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
        let color = Self::paint_color(style);
        self.stmt(format!("bpy.ops.mesh.primitive_cube_add(size=0.3)"));
        self.stmt(format!("{} = bpy.context.object", var));
        self.stmt(format!("{}.name = \"btn_{}\"", var, Self::esc_py(&id.0)));
        self.stmt(format!("{}.data.materials[0].diffuse_color = {}", var, Self::color_str(color)));
        let _ = label;
        let _ = on;
        var
    }
    fn checkout(
        &mut self,
        id: &NodeId,
        label: &str,
        _list: &CellId,
        style: &Style,
        _role: Role,
    ) -> String {
        let var = Self::var_name(id);
        let color = Self::paint_color(style);
        self.stmt(format!("bpy.ops.mesh.primitive_cube_add(size=0.3)"));
        self.stmt(format!("{} = bpy.context.object", var));
        self.stmt(format!("{}.name = \"checkout_{}\"", var, Self::esc_py(&id.0)));
        self.stmt(format!("{}.data.materials[0].diffuse_color = {}", var, Self::color_str(color)));
        let _ = label;
        var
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
        self.stmt(format!("bpy.ops.object.empty_add(type='PLAIN_AXES')"));
        self.stmt(format!("{} = bpy.context.object", var));
        self.stmt(format!("{}.name = \"input_{}\"", var, Self::esc_py(&id.0)));
        let _ = binding;
        let _ = placeholder;
        var
    }
    fn each(&mut self, _id: &NodeId, src: &str, kid: &str, _style: &Style, _role: Role) -> String {
        format!("[clone({}, i) for i in range(len({}))]", kid, src)
    }
    fn img(&mut self, id: &NodeId, src: &str, alt: &str, _style: &Style, _role: Role) -> String {
        let var = Self::var_name(id);
        self.stmt(format!("bpy.ops.mesh.primitive_plane_add(size=0.5)"));
        self.stmt(format!("{} = bpy.context.object", var));
        self.stmt(format!("{}.name = \"img_{}\"", var, Self::esc_py(&id.0)));
        let _ = src;
        let _ = alt;
        var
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
        let spacing = Self::rank_units(rank);
        self.stmt(format!("# grid: {} ({} cols)", id.0, cols));
        self.stmt(format!("bpy.ops.object.empty_add(type='PLAIN_AXES')"));
        self.stmt(format!("{} = bpy.context.object", var));
        self.stmt(format!("{}.name = \"grid_{}\"", var, Self::esc_py(&id.0)));
        self.stmt(format!("layout_grid({}, {}, {})", var, cols, spacing));
        let _ = kids;
        var
    }
    fn screen(
        &mut self,
        id: &NodeId,
        routing: &str,
        kids: &[Unit],
        _style: &Style,
    ) -> String {
        let var = Self::var_name(id);
        self.stmt(format!("bpy.ops.object.empty_add(type='PLAIN_AXES')"));
        self.stmt(format!("{} = bpy.context.object", var));
        self.stmt(format!("{}.name = \"screen_{}\"", var, Self::esc_py(&id.0)));
        let _ = routing;
        let _ = kids;
        var
    }

    fn compute(&mut self, id: &NodeId, wg: u32, kids: &[Unit], _style: &Style, _role: Role) -> String {
        let var = Self::var_name(id);
        self.stmt(format!("bpy.ops.object.empty_add(type='PLAIN_AXES')"));
        self.stmt(format!("{} = bpy.context.object", var));
        self.stmt(format!("{}.name = \"compute_{}\"", var, Self::esc_py(&id.0)));
        let _ = wg;
        let _ = kids;
        var
    }
    fn buffer(&mut self, _id: &NodeId, binding: &CellId, access: crate::ir::BufferAccess, _style: &Style, _role: Role) -> String {
        let access_str = match access {
            crate::ir::BufferAccess::Read => "READ",
            crate::ir::BufferAccess::ReadWrite => "READ_WRITE",
            crate::ir::BufferAccess::Uniform => "UNIFORM",
        };
        format!("# buffer: bind={}, access={}", binding.0, access_str)
    }

    // --- actions --------------------------------------------------------
    fn set(&mut self, cell: &CellId, to: &Val) -> String {
        format!("cells[\"{}\"] = {}", cell.0, self.lit(to))
    }
    fn toggle(&mut self, p: &Path) -> String {
        format!("cells[\"{}\"] = not cells[\"{}\"]", p.root.0, p.root.0)
    }
    fn incr(&mut self, cell: &CellId) -> String {
        format!("cells[\"{}\"] += 1", cell.0)
    }
    fn append(
        &mut self,
        list: &CellId,
        _seq: &CellId,
        row: &[(String, String)],
        _resets: &[(String, String)],
    ) -> String {
        let fields = row.iter().map(|(k, v)| format!("\"{}\": {}", k, v)).collect::<Vec<_>>().join(", ");
        format!("cells[\"{}\"].append({{{}}})", list.0, fields)
    }
    fn drop(&mut self, list: &CellId, key: &str) -> String {
        format!("cells[\"{}\"] = [k for k in cells[\"{}\"] if k != \"{}\"]", list.0, list.0, key)
    }
    fn patch(&mut self, p: &Path, to: &Val) -> String {
        format!("cells[\"{}\"] = {}", p.root.0, self.lit(to))
    }
    fn r#move(&mut self, from: &CellId, _to: &CellId, _key: &str, _between: Option<&str>) -> String {
        format!("# move {}", from.0)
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
                        x: None, y: None, w: None, h: None,
                    }],
                ),
                style: Default::default(),
                role: Role::RNone,
            },
            clock: None,
        }
    }

    #[test]
    fn blender_emits_python() {
        let doc = sample_app();
        let mut target = BlenderTarget::new();
        let output = app(&doc, &mut target);
        assert!(output.contains("bpy.ops"), "should call bpy.ops: {}", output);
        assert!(output.contains("import bpy"), "should import bpy: {}", output);
        assert!(output.contains("cells"), "should define cells: {}", output);
    }
}
