//! The Unreal Engine target — a UE5 Data Asset / Blueprint data [`super::Target`] impl.
//!
//! Emits a JSON representation of the IR that can be consumed by Unreal Engine 5:
//!
//! 1. **Data Table import** — the `rows` array maps directly to a UE5 Data Table
//!    where each row is a struct instance.
//! 2. **Editor Utility Widget** — the `widget` descriptor describes a UMG widget
//!    tree that can be constructed via the `UWidgetBlueprint` Python API.
//! 3. **Blueprint node graph** — the `graph` section describes a Visual
//!    Scripting graph: nodes are `NodeKind` variants, wires are `EdgeData`.
//!
//! The JSON is byte-stable (deterministic key order), so two equal IR documents
//! produce byte-identical output — the same canonical-form guarantee the kernel
//! gives every other target.

use crate::emit::{FileParts, Target, Unit};
use crate::scale::Style;
use crate::ir::{self, Bin, CellId, Dir, Fn, NodeId, Path, Pred, Role, SpaceRank, Ty, Val};

/// Unreal Engine output target. Emits JSON for UE5 consumption.
pub struct UnrealTarget {
    /// Row descriptors for Data Table import.
    pub rows: Vec<String>,
    /// Warnings collected during the walk.
    pub warnings: Vec<String>,
}

impl UnrealTarget {
    /// Create a fresh Unreal target.
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Cell id → UE-safe variable name.
    fn var_name(id: &CellId) -> String {
        format!("Cell_{}", id.0.replace('-', "_"))
    }

    /// Type step → UMG font size.
    fn step_size(step: Option<crate::scale::TypeStep>) -> f64 {
        match step {
            Some(crate::scale::TypeStep::TsM2) => 9.0,
            Some(crate::scale::TypeStep::TsM1) => 11.0,
            Some(crate::scale::TypeStep::Ts0) => 13.0,
            Some(crate::scale::TypeStep::Ts1) => 12.0,
            Some(crate::scale::TypeStep::Ts2) => 14.0,
            Some(crate::scale::TypeStep::Ts3) => 18.0,
            Some(crate::scale::TypeStep::Ts4) => 24.0,
            Some(crate::scale::TypeStep::Ts5) => 32.0,
            Some(crate::scale::TypeStep::Ts6) => 48.0,
            Some(crate::scale::TypeStep::Ts7) => 72.0,
            _ => 13.0,
        }
    }

    /// Space rank → UMG spacing (pixels).
    fn rank_spacing(rank: SpaceRank) -> f64 {
        match rank {
            SpaceRank::Micro => 2.0,
            SpaceRank::Inline => 4.0,
            SpaceRank::Within => 8.0,
            SpaceRank::GroupPad => 12.0,
            SpaceRank::Between => 16.0,
            SpaceRank::Sections => 32.0,
            SpaceRank::Page => 64.0,
        }
    }

    /// Color role → UE linear color (0-1 range).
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

    /// JSON-escape a string.
    fn esc_json(s: &str) -> String {
        s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r").replace('\t', "\\t")
    }

    /// Emit a UE-style float array.
    fn color_json(c: [f64; 4]) -> String {
        format!("[{:.3},{:.3},{:.3},{:.3}]", c[0], c[1], c[2], c[3])
    }
}

impl Default for UnrealTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl Target for UnrealTarget {
    fn name(&self) -> &'static str { "unreal" }
    fn ext(&self) -> &'static str { "json" }
    fn skin(&self, _name: &str) -> Option<Box<dyn Target>> { None }

    fn lit(&mut self, v: &Val) -> String {
        match v {
            Val::VInt(i) => i.to_string(),
            Val::VStr(s) => format!("\"{}\"", Self::esc_json(s)),
            Val::VBool(b) => b.to_string(),
            Val::VList(_, _) => "[]".into(),
            Val::VRec(_) => "{}".into(),
        }
    }
    fn read(&mut self, c: &CellId) -> String { Self::var_name(c) }
    fn field(&mut self, name: &str) -> String { format!("item.{}", name) }
    fn bin(&mut self, op: Bin, l: &str, r: &str) -> String {
        let op_str = match op { Bin::BAdd => "+", Bin::BSub => "-", Bin::BMul => "*", Bin::BDiv => "/", Bin::BMod => "%" };
        format!("({} {} {})", l, op_str, r)
    }
    fn lam(&mut self, f: Fn, of: &str) -> String {
        match f {
            Fn::FCount => format!("{}.Length", of),
            Fn::FUpper => format!("{}.ToUpper()", of),
            Fn::FIdStr => of.to_string(),
            Fn::FShowInt => format!("{}.ToString()", of),
            Fn::FShowBool => format!("{}.ToString()", of),
            Fn::FReadInt => format!("FCString::Atoi(*{})", of),
            Fn::FProject(field) => format!("{}.{}", of, field),
            Fn::FSort(field, ord) => {
                let dir = match ord { ir::Ord::Up => "Asc", ir::Ord::Down => "Desc" };
                format!("/* sort {} {} */ {}", field, dir, of)
            }
            Fn::FFilter(p) => format!("/* filter {} */ {}", p.field, of),
        }
    }
    fn keep(&mut self, p: &Pred, of: &str, to: &str) -> String {
        format!("{}.Where([](auto& item) {{ return item.{} == {}; }})", of, p.field, to)
    }

    fn state(&mut self, id: &CellId, _ty: &Ty, init: &Val) -> String {
        let var = Self::var_name(id);
        let plain = id.0.replace('-', "_");
        let val_str = self.lit(init);
        self.rows.push("  \"".to_string() + &plain + &"\": {\"value\": " + &val_str + "}");
        "UPROPERTY(EditAnywhere, BlueprintReadWrite)\nFString ".to_string() + &var + &" = " + &self.lit(init) + ";"
    }
    fn derive(&mut self, id: &CellId, _ty: &Ty, from: &str) -> String {
        let var = Self::var_name(id);
        "UPROPERTY(BlueprintReadOnly)\nFString ".to_string() + &var + &" = " + from + ";"
    }
    fn handler(&mut self, name: &str, body: &str, _row: bool) -> String {
        "UFUNCTION(BlueprintCallable)\nvoid Handler_".to_string() + name + "();\n// " + body
    }

    fn file(&mut self, parts: FileParts<'_>) -> String {
        let mut out = String::from("{\n");
        out += "  \"Version\": 0,\n";
        out += "  \"Type\": \"ValoricUnrealExport\",\n";
        out += "  \"Generator\": \"valoric kernel v0\",\n";
        if let Some(header) = parts.header {
            out += header;
            out += "\n";
        }
        if !self.rows.is_empty() {
            out += "  \"DataRows\": {\n";
            out += &self.rows.join(",\n");
            out += "\n  },\n";
        }
        out += "  \"Widget\": {\n";
        out += "    \"Class\": \"UValoricGeneratedWidget\",\n";
        out += "    \"Root\": ";
        if let Some(body) = parts.body {
            out += body;
        }
        out += "\n  }\n}\n";
        out
    }
    fn tree(&mut self, unit: &str) -> String {
        "{\"Type\": \"WidgetTree\", \"Content\": ".to_string() + unit + "}"
    }

    fn stack(&mut self, _id: &NodeId, dir: Dir, rank: SpaceRank, kids: &[Unit], _style: &Style, _role: Role) -> String {
        let spacing = Self::rank_spacing(rank);
        let orient = if dir == Dir::DH { "HBoxPanel" } else { "VBoxPanel" };
        let kid_json: Vec<String> = kids.iter().map(|u| u.body.clone()).collect();
        format!("{{\"Class\": \"{}\", \"Spacing\": {}, \"Children\": [{}]}}", orient, spacing, kid_json.join(", "))
    }
    fn text(&mut self, _id: &NodeId, body: &str, style: &Style, role: Role) -> String {
        let size = Self::step_size(style.step);
        let color = Self::paint_color(style);
        let tag = match role {
            Role::RHead => "TextBlockHead",
            Role::RSub => "TextBlockSub",
            Role::RBody => "TextBlockBody",
            Role::RNote => "TextBlockNote",
            _ => "TextBlock",
        };
        format!("{{\"Class\": \"{}\", \"Text\": \"{}\", \"FontSize\": {}, \"Color\": {}}}",
            tag, Self::esc_json(body), size, Self::color_json(color))
    }
    fn button(&mut self, _id: &NodeId, label: &str, on: &str, _row: bool, style: &Style, _role: Role) -> String {
        let color = Self::paint_color(style);
        format!("{{\"Class\": \"Button\", \"Label\": \"{}\", \"OnClick\": \"Handler_{}\", \"Color\": {}}}",
            Self::esc_json(label), on, Self::color_json(color))
    }
    fn checkout(&mut self, _id: &NodeId, label: &str, _list: &CellId, style: &Style, _role: Role) -> String {
        let color = Self::paint_color(style);
        format!("{{\"Class\": \"ButtonCheckout\", \"Label\": \"{}\", \"Color\": {}}}",
            Self::esc_json(label), Self::color_json(color))
    }
    fn input(&mut self, _id: &NodeId, binding: &str, placeholder: &str, _style: &Style, _role: Role) -> String {
        format!("{{\"Class\": \"EditableTextBox\", \"Binding\": \"{}\", \"Placeholder\": \"{}\"}}",
            binding, Self::esc_json(placeholder))
    }
    fn each(&mut self, _id: &NodeId, src: &str, kid: &str, _style: &Style, _role: Role) -> String {
        format!("{{\"Class\": \"ListView\", \"Source\": \"{}\", \"ItemTemplate\": {}}}", src, kid)
    }
    fn img(&mut self, _id: &NodeId, src: &str, alt: &str, _style: &Style, _role: Role) -> String {
        format!("{{\"Class\": \"Image\", \"Source\": \"{}\", \"Alt\": \"{}\"}}",
            Self::esc_json(src), Self::esc_json(alt))
    }
    fn grid(&mut self, _id: &NodeId, cols: usize, rank: SpaceRank, kids: &[Unit], _style: &Style, _role: Role) -> String {
        let spacing = Self::rank_spacing(rank);
        let kid_json: Vec<String> = kids.iter().map(|u| u.body.clone()).collect();
        format!("{{\"Class\": \"UniformGrid\", \"Columns\": {}, \"Spacing\": {}, \"Children\": [{}]}}",
            cols, spacing, kid_json.join(", "))
    }
    fn screen(&mut self, _id: &NodeId, routing: &str, kids: &[Unit], _style: &Style) -> String {
        let kid_json: Vec<String> = kids.iter().map(|u| u.body.clone()).collect();
        format!("{{\"Class\": \"WidgetSwitcher\", \"ActiveWidget\": \"{}\", \"Children\": [{}]}}",
            Self::esc_json(routing), kid_json.join(", "))
    }

    fn compute(&mut self, _id: &NodeId, wg: u32, kids: &[Unit], _style: &Style, _role: Role) -> String {
        let kid_json: Vec<String> = kids.iter().map(|u| u.body.clone()).collect();
        format!("{{\"Class\": \"ComputeShader\", \"WorkgroupSize\": {}, \"Body\": [{}]}}", wg, kid_json.join(", "))
    }
    fn buffer(&mut self, _id: &NodeId, binding: &CellId, access: crate::ir::BufferAccess, _style: &Style, _role: Role) -> String {
        let access_str = match access {
            crate::ir::BufferAccess::Read => "Read",
            crate::ir::BufferAccess::ReadWrite => "ReadWrite",
            crate::ir::BufferAccess::Uniform => "Uniform",
        };
        format!("{{\"Class\": \"ShaderBuffer\", \"Binding\": \"{}\", \"Access\": \"{}\"}}", binding.0, access_str)
    }

    fn set(&mut self, cell: &CellId, to: &Val) -> String {
        format!("{} = {}", Self::var_name(cell), self.lit(to))
    }
    fn toggle(&mut self, p: &Path) -> String {
        let v = Self::var_name(&p.root);
        format!("{} = !{}", v, v)
    }
    fn incr(&mut self, cell: &CellId) -> String {
        let v = Self::var_name(cell);
        format!("{} += 1", v)
    }
    fn append(&mut self, list: &CellId, _seq: &CellId, row: &[(String, String)], _resets: &[(String, String)]) -> String {
        let fields = row.iter().map(|(k, v)| format!("{}: {}", k, v)).collect::<Vec<_>>().join(", ");
        let v = Self::var_name(list);
        format!("{}.Add({{{}}})", v, fields)
    }
    fn drop(&mut self, list: &CellId, key: &str) -> String {
        let v = Self::var_name(list);
        format!("{}.Remove(\"{}\")", v, key)
    }
    fn patch(&mut self, p: &Path, to: &Val) -> String {
        format!("{} = {}", Self::var_name(&p.root), self.lit(to))
    }
    fn r#move(&mut self, from: &CellId, _to: &CellId, key: &str, _between: Option<&str>) -> String {
        format!("{}.Move(\"{}\")", Self::var_name(from), key)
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
            cells: vec![Cell { id: CellId("count".into()), ty: Ty::TInt, init: Some(Val::VInt(0)), from: None }],
            edges: vec![],
            root: Node {
                id: NodeId("root".into()),
                k: NodeKind::NStack(Dir::DV, SpaceRank::Page, vec![
                    ChildEntry { id: NodeId("t".into()), pos: "0".into(), k: NodeKind::NText("ue".into()),
                        style: Default::default(), role: Role::RNone, x: None, y: None, w: None, h: None },
                ]),
                style: Default::default(), role: Role::RNone,
            },
            clock: None,
        }
    }

    #[test]
    fn unreal_emits_json() {
        let doc = sample_app();
        let mut target = UnrealTarget::new();
        let output = app(&doc, &mut target);
        assert!(output.contains("\"Version\""), "should have Version: {}", output);
        assert!(output.contains("\"Widget\""), "should have Widget: {}", output);
    }
}
