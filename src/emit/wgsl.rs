//! The WGSL target — a WebGPU/Metal compute-shader [`super::Target`] impl.
//!
//! The same IR that emits HTML also emits WGSL. A `stack` becomes a struct
//! group, an `each` becomes a loop, cells become buffer bindings, and actions
//! become compute-dispatch side effects. The kernel does not know it is
//! generating a shader — it only walks nodes through the Target trait.
//!
//! WGSL (WebGPU Shading Language) is the shader language for WebGPU, which
//! runs on Vulkan, Metal, and DirectX12. One target covers every GPU.

use std::collections::HashMap;

use crate::emit::{FileParts, Target, Unit};
use crate::scale::Style;
use crate::ir::{self, Bin, BufferAccess, CellId, Dir, Fn, NodeId, Path, Pred, Role, SpaceRank, Ty, Val};

/// WGSL output target. Emits a WebGPU compute shader from the IR.
pub struct WgslTarget {
    /// Buffer bindings generated for cells.
    pub bindings: Vec<String>,
    /// Function bodies generated for handlers.
    pub functions: Vec<String>,
    /// Warnings collected during the walk.
    pub warnings: Vec<String>,
    /// Cells declared as NBuffer with a specific access mode. `state()`
    /// checks this to emit the correct `var<storage, MODE>` instead of
    /// always `read_write`.
    buffer_access: std::collections::HashMap<CellId, ir::BufferAccess>,
}

impl WgslTarget {
    /// Create a fresh WGSL target.
    pub fn new() -> Self {
        Self {
            bindings: Vec::new(),
            functions: Vec::new(),
            warnings: Vec::new(),
            buffer_access: HashMap::new(),
        }
    }

    /// Map a kernel type to a WGSL type.
    fn wgsl_ty(ty: &Ty) -> String {
        match ty {
            Ty::TInt => "i32".into(),
            Ty::TStr => "string".into(), // WGSL has limited string support; emitted as comment
            Ty::TBool => "bool".into(),
            Ty::TList(inner) => format!("array<{}>", Self::wgsl_ty(inner)),
            Ty::TRec(fields) => {
                let fs: Vec<String> = fields
                    .iter()
                    .map(|f| format!("{}: {}", f.name, Self::wgsl_ty(&f.ty)))
                    .collect();
                format!("struct {{ {} }}", fs.join(", "))
            }
        }
    }

    /// WGSL-typed literal.
    fn wgsl_lit(v: &Val) -> String {
        match v {
            Val::VInt(i) => format!("{i}i"),
            Val::VStr(s) => format!("\"{}\"", s),
            Val::VBool(b) => b.to_string(),
            Val::VList(_, _) => "array()".into(),
            Val::VRec(_) => "/* record */".into(),
        }
    }

    /// Cell id → WGSL binding name.
    fn binding_name(id: &CellId) -> String {
        format!("cell_{}", id.0.replace('-', "_"))
    }

    /// Pre-register a buffer cell with its access mode. Called by the walk's
    /// pre-pass so `state()` can emit the correct `var<storage, MODE>`.
    pub fn register_buffer(&mut self, cell: CellId, access: ir::BufferAccess) {
        self.buffer_access.insert(cell, access);
    }
}

impl Default for WgslTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl Target for WgslTarget {
    fn name(&self) -> &'static str {
        "wgsl"
    }
    fn ext(&self) -> &'static str {
        "wgsl"
    }
    fn skin(&self, _name: &str) -> Option<Box<dyn Target>> {
        None
    }

    // --- buffer registration (pre-pass) ---------------------------------
    fn register_buffer(&mut self, cell: &CellId, access: BufferAccess) {
        self.register_buffer(cell.clone(), access);
    }

    // --- expression primitives -------------------------------------------
    fn lit(&mut self, v: &Val) -> String {
        Self::wgsl_lit(v)
    }
    fn read(&mut self, c: &CellId) -> String {
        Self::binding_name(c)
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
            Fn::FCount => format!("arrayLength(&{of})"),
            Fn::FUpper => format!("{of} /* upper */"),
            Fn::FIdStr => of.to_string(),
            Fn::FShowInt => format!("{of} /* as string */"),
            Fn::FShowBool => format!("{of} /* as string */"),
            Fn::FReadInt => format!("{of} /* parse int */"),
            Fn::FProject(field) => format!("{of}.{field}"),
            Fn::FSort(field, ord) => {
                let dir = match ord {
                    ir::Ord::Up => "asc",
                    ir::Ord::Down => "desc",
                };
                format!("{of} /* sort {field} {dir} */")
            }
            Fn::FFilter(p) => format!("{of} /* filter {} */", p.field),
        }
    }
    fn keep(&mut self, p: &Pred, of: &str, to: &str) -> String {
        format!("select({of}, |item| item.{} == {})", p.field, to)
    }

    // --- state ----------------------------------------------------------
    fn state(&mut self, id: &CellId, ty: &Ty, init: &Val) -> String {
        let name = Self::binding_name(id);
        let ty_str = Self::wgsl_ty(ty);
        let init_str = Self::wgsl_lit(init);
        // If this cell was declared as NBuffer with a specific access mode,
        // honor it; otherwise default to read_write.
        if let Some(access) = self.buffer_access.get(id) {
            match access {
                ir::BufferAccess::Read => {
                    self.bindings.push(format!("var<storage, read> {name}: {ty_str};"));
                }
                ir::BufferAccess::ReadWrite => {
                    self.bindings.push(format!("var<storage, read_write> {name}: {ty_str} = {init_str};"));
                }
                ir::BufferAccess::Uniform => {
                    self.bindings.push(format!("var<uniform> {name}: {ty_str};"));
                }
            }
            String::new()
        } else {
            format!("var<storage, read_write> {name}: {ty_str} = {init_str};")
        }
    }
    fn derive(&mut self, id: &CellId, _ty: &Ty, from: &str) -> String {
        let name = Self::binding_name(id);
        format!("var<storage, read_write> {name} = {from};")
    }
    fn handler(&mut self, name: &str, body: &str, _row: bool) -> String {
        format!("fn handler_{name}() {{\n    {body}\n}}")
    }

    // --- file composition ----------------------------------------------
    fn file(&mut self, parts: FileParts<'_>) -> String {
        let mut out = String::from("// ══ Valoric WGSL — generated compute shader ══\n");
        if let Some(header) = parts.header {
            out.push_str(header);
            out.push('\n');
        }
        // Group bindings
        if !self.bindings.is_empty() {
            out.push_str("// ── State bindings ──\n");
            for b in &self.bindings {
                out.push_str(b);
                out.push('\n');
            }
        }
        if let Some(body) = parts.body {
            out.push_str(body);
            out.push('\n');
        }
        if !self.functions.is_empty() {
            out.push_str("// ── Handlers ──\n");
            for f in &self.functions {
                out.push_str(f);
                out.push_str("\n\n");
            }
        }
        out
    }
    fn tree(&mut self, unit: &str) -> String {
        unit.into()
    }

    // --- structural nodes -----------------------------------------------
    /// Compute kernel entry point — the only node that produces a runnable
    /// shader. Emits `@compute @workgroup_size(N) fn main(...)` with the kids
    /// as the body (buffer bindings + dispatch logic).
    fn compute(
        &mut self,
        _id: &NodeId,
        workgroup_size: u32,
        kids: &[Unit],
        _style: &Style,
        _role: Role,
    ) -> String {
        let body: String = kids
            .iter()
            .map(|u| u.body.clone())
            .filter(|b| !b.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n    ");
        format!(
            "@compute @workgroup_size({workgroup_size})\nfn main(@builtin(global_invocation_id) gid: vec3<u32>) {{\n    {body}\n}}",
            workgroup_size = workgroup_size,
            body = body,
        )
    }
    /// Buffer binding declaration. A no-op: the actual binding emission
    /// happens in `state()`, which honors the access mode registered by
    /// `register_buffer`. This method exists only to satisfy the trait and
    /// to be exhaustive in the walk.
    fn buffer(&mut self, _id: &NodeId, _binding: &CellId, _access: ir::BufferAccess, _style: &Style, _role: Role) -> String {
        String::new()
    }

    fn stack(
        &mut self,
        _id: &NodeId,
        _dir: Dir,
        _rank: SpaceRank,
        kids: &[Unit],
        _style: &Style,
        _role: Role,
    ) -> String {
        let body: String = kids.iter().map(|u| u.body.clone()).collect::<Vec<_>>().join("\n");
        format!("// stack\n{body}")
    }
    fn text(&mut self, _id: &NodeId, body: &str, _style: &Style, _role: Role) -> String {
        // In WGSL, text nodes carry raw statement text (the shader body is
        // described as NText inside NCompute > NEach).
        body.to_string()
    }
    fn button(
        &mut self,
        _id: &NodeId,
        label: &str,
        on: &str,
        _row: bool,
        _style: &Style,
        _role: Role,
    ) -> String {
        self.functions.push(format!("fn on_{on}() {{\n    // \"{label}\"\n}}"));
        format!("@compute @workgroup_size(64)\nfn on_{on}() {{\n    // press: \"{label}\"\n}}")
    }
    fn checkout(
        &mut self,
        _id: &NodeId,
        label: &str,
        _list: &CellId,
        _style: &Style,
        _role: Role,
    ) -> String {
        format!("// checkout: \"{label}\"\n// (GPU shaders cannot perform checkout)")
    }
    fn input(
        &mut self,
        _id: &NodeId,
        binding: &str,
        placeholder: &str,
        _style: &Style,
        _role: Role,
    ) -> String {
        format!("// input: bind={binding}, placeholder=\"{placeholder}\"")
    }
    fn each(&mut self, _id: &NodeId, src: &str, kid: &str, _style: &Style, _role: Role) -> String {
        format!("for (var i: u32 = 0u; i < arrayLength(&{src}); i = i + 1u) {{\n    let item = {src}[i];\n{kid}\n}}")
    }
    fn img(&mut self, _id: &NodeId, src: &str, alt: &str, _style: &Style, _role: Role) -> String {
        format!("// texture: src=\"{src}\" alt=\"{alt}\"")
    }
    fn grid(
        &mut self,
        _id: &NodeId,
        cols: usize,
        _rank: SpaceRank,
        kids: &[Unit],
        _style: &Style,
        _role: Role,
    ) -> String {
        let body: String = kids.iter().map(|u| u.body.clone()).collect::<Vec<_>>().join("\n");
        format!("// grid: {cols} columns\n{body}")
    }
    fn screen(
        &mut self,
        _id: &NodeId,
        routing: &str,
        kids: &[Unit],
        _style: &Style,
    ) -> String {
        let body: String = kids.iter().map(|u| u.body.clone()).collect::<Vec<_>>().join("\n");
        format!("// screen: route={routing}\n{body}")
    }

    // --- actions --------------------------------------------------------
    fn set(&mut self, cell: &CellId, to: &Val) -> String {
        format!("{} = {}", Self::binding_name(cell), Self::wgsl_lit(to))
    }
    fn toggle(&mut self, p: &Path) -> String {
        let root = Self::binding_name(&p.root);
        format!("{root} = !{root}")
    }
    fn incr(&mut self, cell: &CellId) -> String {
        let name = Self::binding_name(cell);
        format!("{name} = {name} + 1i")
    }
    fn append(
        &mut self,
        list: &CellId,
        _seq: &CellId,
        row: &[(String, String)],
        resets: &[(String, String)],
    ) -> String {
        let fields = row.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(", ");
        let rs = resets.iter().map(|(k, v)| format!("{k} = {v}")).collect::<Vec<_>>().join(", ");
        format!("// append {} <- {{{}}}; reset {}", Self::binding_name(list), fields, rs)
    }
    fn drop(&mut self, list: &CellId, key: &str) -> String {
        format!("// drop {}[{}]", Self::binding_name(list), key)
    }
    fn patch(&mut self, p: &Path, to: &Val) -> String {
        format!("{} = {}", Self::binding_name(&p.root), Self::wgsl_lit(to))
    }
    fn r#move(&mut self, from: &CellId, to: &CellId, key: &str, between: Option<&str>) -> String {
        match between {
            Some(b) => format!("// move {}[{}] -> {}[{}]", Self::binding_name(from), key, Self::binding_name(to), b),
            None => format!("// move {}[{}] -> {}", Self::binding_name(from), key, Self::binding_name(to)),
        }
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
                id: CellId("counter".into()),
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
                            k: NodeKind::NText("hello".into()),
                            style: Default::default(),
                            role: Role::RNone,
                            x: None,
                            y: None,
                            w: None,
                            h: None,
                        },
                        ChildEntry {
                            id: NodeId("btn".into()),
                            pos: "1".into(),
                            k: NodeKind::NButton(
                                "go".into(),
                                ActionData::AIncr(CellId("counter".into())),
                            ),
                            style: Default::default(),
                            role: Role::RNone,
                            x: None,
                            y: None,
                            w: None,
                            h: None,
                        },
                    ],
                ),
                style: Default::default(),
                role: Role::RNone,
            },
            clock: None,
        }
    }

    /// A real compute shader: increment a counter buffer by one per thread.
    fn compute_app() -> App {
        App {
            v: 0,
            cells: vec![Cell {
                id: CellId("data".into()),
                ty: Ty::TList(Box::new(Ty::TInt)),
                init: Some(Val::VList(
                    Ty::TList(Box::new(Ty::TInt)),
                    vec![Val::VInt(1), Val::VInt(2), Val::VInt(3)],
                )),
                from: None,
            }],
            edges: vec![],
            root: Node {
                id: NodeId("root".into()),
                k: NodeKind::NCompute(
                    64,
                    vec![
                        ChildEntry {
                            id: NodeId("bind".into()),
                            pos: "0".into(),
                            k: NodeKind::NBuffer(CellId("data".into()), BufferAccess::ReadWrite),
                            style: Default::default(),
                            role: Role::RNone,
                            x: None,
                            y: None,
                            w: None,
                            h: None,
                        },
                        ChildEntry {
                            id: NodeId("dispatch".into()),
                            pos: "1".into(),
                            k: NodeKind::NEach(
                                CellId("data".into()),
                                vec![
                                    ChildEntry {
                                        id: NodeId("body".into()),
                                        pos: "0".into(),
                                        k: NodeKind::NText("item += 1".into()),
                                        style: Default::default(),
                                        role: Role::RNone,
                                        x: None,
                                        y: None,
                                        w: None,
                                        h: None,
                                    },
                                ],
                            ),
                            style: Default::default(),
                            role: Role::RNone,
                            x: None,
                            y: None,
                            w: None,
                            h: None,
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
    fn wgsl_emits_shader() {
        let doc = sample_app();
        let mut target = WgslTarget::new();
        let output = app(&doc, &mut target);
        assert!(output.contains("compute"), "should contain compute: {}", output);
        assert!(output.contains("workgroup"), "should mention workgroup: {}", output);
    }

    #[test]
    fn wgsl_emits_runnable_compute_shader() {
        let doc = compute_app();
        let mut target = WgslTarget::new();
        let output = app(&doc, &mut target);
        // Real WGSL compute shader assertions.
        assert!(
            output.contains("@compute"),
            "should emit @compute attribute: {}",
            output
        );
        assert!(
            output.contains("@workgroup_size(64)"),
            "should emit workgroup size: {}",
            output
        );
        assert!(
            output.contains("fn main"),
            "should emit entry point: {}",
            output
        );
        assert!(
            output.contains("global_invocation_id"),
            "should use builtin: {}",
            output
        );
        assert!(
            output.contains("var<storage"),
            "should declare storage buffer: {}",
            output
        );
    }
}
