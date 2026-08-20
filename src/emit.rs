//! The emission seam — the only way to *render* an [`ir::App`].
//!
//! Faithful port of `kernel/emit/Target.hx` + `Registry.hx`. A `Target` is one
//! output format. Adding an [`ir::NodeKind`] variant or an
//! [`ir::ActionData`] constructor breaks every `Target` impl at compile time —
//! that property is the difference between a compiler and a generator, and it
//! is the load-bearing invariant of this whole crate. Every output format
//! (HTML, React, Svelte, Vue, JS, CSS, WGSL, …) is just a `Target` impl.
//!
//! The walk composes fragments bottom-up: children render before their parent
//! and arrive as strings, so a target never recurses and never sees the
//! document. Expression syntax lives in the trait — three leaf primitives
//! (`lit`, `read`, `field`) plus three composition seats (`bin`, `lam`,
//! `keep`) — so a target spells its own operators and the core stays
//! target-agnostic.

use std::collections::HashMap;

use crate::ir::{
    self, ActionData, App, AField, Bin, BufferAccess, CellId, ChildEntry, Expr, Fn, NodeId,
    NodeKind, Path, Pred, Role, SpaceRank, Ty, Val,
};
use crate::scale::Style;

pub mod html;
pub mod wgsl;
pub mod threejs;
pub mod react;
pub mod unreal;
pub mod blender;

/// The pieces [`Target::file`] composes. A target reads what it needs; the walk
/// produces all of them so no piece is silently lost when the walk changes.
#[derive(Debug, Clone, Default)]
pub struct FileParts<'a> {
    pub header: Option<&'a str>,
    pub css: Option<&'a str>,
    pub body: Option<&'a str>,
}

/// One rendered child: a wire role and its body. Mirrors `Target.Kid`.
#[derive(Debug, Clone)]
pub struct Unit {
    pub role: ir::Role,
    pub body: String,
}

/// A target — one output format. The method set is closed and exhaustive over
/// `NodeKind` (9) and `ActionData` (7); the registry ships targets by name.
pub trait Target {
    /// The target's wire name — the key `Registry` ships under.
    fn name(&self) -> &'static str;
    /// The file extension emitted files carry (without the dot).
    fn ext(&self) -> &'static str;

    // --- skin / theme -----------------------------------------------------
    /// Resolve a named skin. A skin is the target's way of saying "the same
    /// document, a different look" without touching the IR.
    fn skin(&self, name: &str) -> Option<Box<dyn Target>>;

    // --- expression primitives (leaves) -----------------------------------
    /// A literal value written into the document.
    fn lit(&mut self, v: &Val) -> String;
    /// A cell in expression position (`count` / `$count` / `count.value`).
    fn read(&mut self, c: &CellId) -> String;
    /// A field of the enclosing repeater's item.
    fn field(&mut self, name: &str) -> String;

    // --- expression composition -------------------------------------------
    /// An operator over two already-rendered operands. Each target spells its
    /// own operators, so the core never hard-codes `Math.trunc` or `%`.
    fn bin(&mut self, op: Bin, l: &str, r: &str) -> String;
    /// A λ over one rendered operand.
    fn lam(&mut self, f: Fn, of: &str) -> String;
    /// A filter: keep rows whose `p.field` equals the rendered `to`. The
    /// predicate carries the field name; `of`/`to` are rendered operands.
    fn keep(&mut self, p: &Pred, of: &str, to: &str) -> String;

    // --- state shape ------------------------------------------------------
    /// A stated cell (init value). `ty` is the cell's type; `init` its start.
    fn state(&mut self, id: &CellId, ty: &Ty, init: &Val) -> String;
    /// A derived cell: `from` is the source expression, already rendered in
    /// the target's expression language.
    fn derive(&mut self, id: &CellId, ty: &Ty, from: &str) -> String;

    // --- handlers ---------------------------------------------------------
    /// An event handler named `name`, body `body`, scoped to a row when the
    /// press originated inside an `NEach`.
    fn handler(&mut self, name: &str, body: &str, row: bool) -> String;

    // --- file/root composition --------------------------------------------
    /// Compose a whole file from the pieces the walk produced.
    fn file(&mut self, parts: FileParts<'_>) -> String;
    /// Pre-register a buffer binding so `state()` can skip double-emission.
    /// The WGSL target populates its `buffer_access` map; others no-op.
    fn register_buffer(&mut self, cell: &CellId, access: BufferAccess) {}
    /// Where the assembled unit lives (a project target overrides this).
    fn tree(&mut self, unit: &str) -> String;

    // --- structural nodes (the nine `NodeKind` ctors) ---------------------
    fn stack(&mut self, id: &NodeId, dir: Dir, rank: SpaceRank, kids: &[Unit], style: &Style, role: Role) -> String;
    fn text(&mut self, id: &NodeId, body: &str, style: &Style, role: Role) -> String;
    fn button(&mut self, id: &NodeId, label: &str, on: &str, row: bool, style: &Style, role: Role) -> String;
    fn checkout(&mut self, id: &NodeId, label: &str, list: &CellId, style: &Style, role: Role) -> String;
    fn input(&mut self, id: &NodeId, binding: &str, placeholder: &str, style: &Style, role: Role) -> String;
    fn each(&mut self, id: &NodeId, src: &str, kid: &str, style: &Style, role: Role) -> String;
    fn img(&mut self, id: &NodeId, src: &str, alt: &str, style: &Style, role: Role) -> String;
    fn grid(&mut self, id: &NodeId, cols: usize, rank: SpaceRank, kids: &[Unit], style: &Style, role: Role) -> String;
    fn screen(&mut self, id: &NodeId, routing: &str, kids: &[Unit], style: &Style) -> String;
    /// Compute kernel entry point. `workgroup_size` is the X dimension; kids
    /// are the body (buffer bindings + dispatch logic).
    fn compute(&mut self, id: &NodeId, workgroup_size: u32, kids: &[Unit], style: &Style, role: Role) -> String;
    /// Buffer binding declaration. `binding` names the cell; `access` is the
    /// GPU access mode.
    fn buffer(&mut self, id: &NodeId, binding: &CellId, access: BufferAccess, style: &Style, role: Role) -> String;

    // --- action handlers (the seven `ActionData` ctors) -------------------
    /// Each takes raw IR and renders internally — the walk never holds an
    /// expression here, so an action method holds no expression syntax.
    fn set(&mut self, cell: &CellId, to: &Val) -> String;
    fn toggle(&mut self, p: &Path) -> String;
    fn incr(&mut self, cell: &CellId) -> String;
    fn append(&mut self, list: &CellId, seq: &CellId, row: &[(String, String)], resets: &[(String, String)]) -> String;
    fn drop(&mut self, list: &CellId, key: &str) -> String;
    fn patch(&mut self, p: &Path, to: &Val) -> String;
    // `move` is a Rust keyword; the raw-identifier keeps the wire name intact.
    fn r#move(&mut self, from: &CellId, to: &CellId, key: &str, between: Option<&str>) -> String;
}

use ir::Dir;

// ---------------------------------------------------------------------------
// The walk — `app` is the one exhaustive traversal of an `App`. It is the
// heart of `kernel/emit/Emit.hx`. Presented here as a free function over a
// `&mut dyn Target` so every target shares one walk and cannot diverge on
// traversal order.
// ---------------------------------------------------------------------------

/// Render `app` through `t`, returning the composed file string. Pure over the
/// IR: no clock, no RNG, no target-global state beyond `t`'s own accumulation.
pub fn app(app: &App, t: &mut dyn Target) -> String {
    // 0. Pre-pass: register every NBuffer cell so the state walk can skip
    //    double-emitting a buffer that the walk will also declare. The WGSL
    //    target needs this to emit the right access mode; other targets no-op.
    fn find_buffers(k: &NodeKind, t: &mut dyn Target) {
        if let NodeKind::NBuffer(cell, access) = k {
            t.register_buffer(cell, *access);
        }
        match k {
            NodeKind::NStack(_, _, kids)
            | NodeKind::NEach(_, kids)
            | NodeKind::NGrid(_, _, kids)
            | NodeKind::NScreen(_, kids)
            | NodeKind::NCompute(_, kids) => {
                for c in kids {
                    find_buffers(&c.k, t);
                }
            }
            _ => {}
        }
    }
    find_buffers(&app.root.k, t);

    // 1. State: stated cells first (those with an init and no `from`), then
    //    derived cells in dependency order. The IR guarantees a cell has
    //    exactly one origin, so this partition is total.
    let mut stated = Vec::new();
    let mut derived = Vec::new();
    for cell in &app.cells {
        match (&cell.init, &cell.from) {
            (Some(init), None) => stated.push(t.state(&cell.id, &cell.ty, init)),
            (None, Some(from)) => {
                let from_str = expr(from, t);
                derived.push(t.derive(&cell.id, &cell.ty, &from_str));
            }
            (None, None) => {
                let z = ir::zero(&cell.ty);
                stated.push(t.state(&cell.id, &cell.ty, &z));
            }
            (Some(_), Some(_)) => {
                // Unrepresentable in the IR (one origin per cell); the walk
                // states it so a target never silently drops a cell.
                let init = cell.init.as_ref().unwrap();
                stated.push(t.state(&cell.id, &cell.ty, init));
            }
        }
    }

    // 2. The root walk (no edges/bound threading in this foundation slice —
    //    edges bind λ outputs to slots; see `node`).
    let root = node(&app.root, t, app, false);
    let body = t.tree(&root);

    // 3. Compose.
    let parts = FileParts {
        header: None,
        css: None,
        body: Some(&body),
    };
    t.file(parts)
}

fn node(n: &ir::Node, t: &mut dyn Target, app: &App, row: bool) -> String {
    match &n.k {
        NodeKind::NStack(dir, rank, kids) => {
            let units: Vec<Unit> = kids.iter().map(|c| unit(c, t, app, row)).collect();
            t.stack(&n.id, *dir, *rank, &units, &n.style, n.role)
        }
        NodeKind::NText(s) => t.text(&n.id, s, &n.style, n.role),
        NodeKind::NButton(label, action) => {
            // The action is walked for its side effect (a probe records which
            // action the walk visited); the handler *body* is emitted via
            // `t.handler` once edges/bound threading is wired in `app`.
            action_handler(action, t, app, row);
            let on = handler_name(&n.id);
            t.button(&n.id, label, &on, row, &n.style, n.role)
        }
        NodeKind::NInput(cell, placeholder) => {
            let binding = t.read(cell);
            t.input(&n.id, &binding, placeholder, &n.style, n.role)
        }
        NodeKind::NEach(cell, kids) => {
            let src = t.read(cell);
            let kid = if let Some(first) = kids.first() {
                unit(first, t, app, true).body
            } else {
                String::new()
            };
            t.each(&n.id, &src, &kid, &n.style, n.role)
        }
        NodeKind::NImg(src, alt) => t.img(&n.id, src, alt, &n.style, n.role),
        NodeKind::NGrid(cols, rank, kids) => {
            let units: Vec<Unit> = kids.iter().map(|c| unit(c, t, app, row)).collect();
            t.grid(&n.id, ir::cols_count(*cols), *rank, &units, &n.style, n.role)
        }
        NodeKind::NScreen(cell, kids) => {
            let routing = t.read(cell);
            let units: Vec<Unit> = kids.iter().map(|c| unit(c, t, app, row)).collect();
            t.screen(&n.id, &routing, &units, &n.style)
        }
        NodeKind::NCheckout(label, cell) => t.checkout(&n.id, label, cell, &n.style, n.role),
        NodeKind::NCompute(workgroup_size, kids) => {
            let units: Vec<Unit> = kids.iter().map(|c| unit(c, t, app, row)).collect();
            t.compute(&n.id, *workgroup_size, &units, &n.style, n.role)
        }
        NodeKind::NBuffer(cell, access) => t.buffer(&n.id, cell, *access, &n.style, n.role),
    }
}

fn unit(child: &ChildEntry, t: &mut dyn Target, app: &App, row: bool) -> Unit {
    let body = node(
        &ir::Node {
            id: child.id.clone(),
            k: child.k.clone(),
            style: child.style,
            role: child.role,
        },
        t,
        app,
        row,
    );
    Unit {
        role: child.role,
        body,
    }
}

/// A node id is unique in the document and its charset is `[a-z0-9-]`, so one
/// substitution makes an identifier no two nodes can share. Mirrors
/// `Emit.handlerName`.
fn handler_name(id: &NodeId) -> String {
    "on_".to_string() + &id.0.replace('-', "_")
}

fn action_handler(action: &ActionData, t: &mut dyn Target, app: &App, _row: bool) -> String {
    match action {
        ActionData::ASet(cell, to) => t.set(cell, to),
        ActionData::AToggle(path) => t.toggle(path),
        ActionData::AIncr(cell) => t.incr(cell),
        ActionData::AAppend(list, seq, fields) => {
            let row_built = build_row(app, list, seq, fields, t);
            let resets = build_resets(app, fields, t);
            t.append(list, seq, &row_built, &resets)
        }
        ActionData::ADrop(cell, key) => {
            let k = expr(key, t);
            t.drop(cell, &k)
        }
        ActionData::APatch(path, to) => t.patch(path, to),
        ActionData::AMove(from, to, key, between) => t.r#move(from, to, key, between.as_deref()),
    }
}

// ---------------------------------------------------------------------------
// Expression rendering — shared in the walk, parameterized by the target.
// Leaves delegate to the trait primitives; composition delegates to the
// trait's `bin`/`lam`/`keep`. This is the seat a target customizes to spell
// its own expression language.
// ---------------------------------------------------------------------------

fn expr(x: &Expr, t: &mut dyn Target) -> String {
    match x {
        Expr::XLit(v) => t.lit(v),
        Expr::XCell(c) => t.read(c),
        Expr::XField(name) => t.field(name),
        Expr::XBin(op, l, r) => {
            let ls = expr(l, t);
            let rs = expr(r, t);
            t.bin(*op, &ls, &rs)
        }
        Expr::XFn(Fn::FFilter(p), of) => {
            let os = expr(of, t);
            let ts = expr(&p.to, t);
            t.keep(p, &os, &ts)
        }
        Expr::XFn(f, of) => {
            let os = expr(of, t);
            t.lam(f.clone(), &os)
        }
    }
}

// ---------------------------------------------------------------------------
// Append helpers — `row` is the whole appended record in the element type's
// field order; `resets` are the cells the press consumed. Mirrors
// `Emit.row` / `Emit.resets`.
// ---------------------------------------------------------------------------

fn cell_ty<'a>(app: &'a App, id: &CellId) -> Option<&'a Ty> {
    app.cells.iter().find(|c| &c.id == id).map(|c| &c.ty)
}

fn build_row(app: &App, list: &CellId, seq: &CellId, fields: &[AField], t: &mut dyn Target) -> Vec<(String, String)> {
    let of = match cell_ty(app, list) {
        Some(Ty::TList(of)) => of,
        _ => return vec![],
    };
    let fs = match &**of {
        Ty::TRec(fs) => fs,
        _ => return vec![],
    };
    let named: HashMap<&str, String> = fields
        .iter()
        .map(|f| (f.name.as_str(), expr(&f.from, t)))
        .collect();
    // The kernel-issued key: "i" + the counter (NOTES, task 9).
    let key = expr(
        &Expr::XBin(
            Bin::BAdd,
            Box::new(Expr::XLit(Val::VStr("i".into()))),
            Box::new(Expr::XFn(Fn::FShowInt, Box::new(Expr::XCell(seq.clone())))),
        ),
        t,
    );
    fs.iter()
        .map(|f| {
            let from = if f.name == "key" {
                key.clone()
            } else if let Some(v) = named.get(f.name.as_str()) {
                v.clone()
            } else {
                t.lit(&ir::zero(&f.ty))
            };
            (f.name.clone(), from)
        })
        .collect()
}

fn build_resets(app: &App, fields: &[AField], t: &mut dyn Target) -> Vec<(String, String)> {
    fields
        .iter()
        .filter_map(|f| match &f.from {
            Expr::XCell(c) => {
                let ty = cell_ty(app, c).unwrap_or(&Ty::TInt);
                Some((c.to_string(), t.lit(&ir::zero(ty))))
            }
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Registry — ships targets by name. Mirrors `kernel/emit/Registry.hx`.
// ---------------------------------------------------------------------------

/// A registered target plus the skin names it ships.
pub struct Registered<'a> {
    pub name: &'a str,
    pub skins: &'a [&'a str],
    pub make: fn() -> Box<dyn Target + 'a>,
}

/// The built-in registry. Add a target here to make it ship; the `Target`
/// trait's exhaustiveness guarantees a new `NodeKind` breaks every entry at
/// compile time.
pub fn registry<'a>() -> Vec<Registered<'a>> {
    vec![
        Registered {
            name: "html",
            skins: &["clean", "professional", "playful", "editorial"],
            make: || Box::new(crate::emit::html::HtmlTarget::new()),
        },
        Registered {
            name: "wgsl",
            skins: &["default"],
            make: || Box::new(crate::emit::wgsl::WgslTarget::new()),
        },
        Registered {
            name: "threejs",
            skins: &["default"],
            make: || Box::new(crate::emit::threejs::ThreeJsTarget::new()),
        },
        Registered {
            name: "react",
            skins: &["default"],
            make: || Box::new(crate::emit::react::ReactTarget::new()),
        },
        Registered {
            name: "unreal",
            skins: &["default"],
            make: || Box::new(crate::emit::unreal::UnrealTarget::new()),
        },
        Registered {
            name: "blender",
            skins: &["default"],
            make: || Box::new(crate::emit::blender::BlenderTarget::new()),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A probe target that records which methods the walk invokes — used to
    /// verify the walk is exhaustive over a document's constructors.
    struct Probe {
        pub seen: Vec<String>,
    }

    impl Probe {
        fn new() -> Self {
            Self { seen: Vec::new() }
        }
    }

    impl Target for Probe {
        fn name(&self) -> &'static str {
            "probe"
        }
        fn ext(&self) -> &'static str {
            "probe"
        }
        fn skin(&self, _: &str) -> Option<Box<dyn Target>> {
            None
        }
        fn lit(&mut self, v: &Val) -> String {
            self.seen.push(format!("lit({:?})", v));
            format!("{:?}", v)
        }
        fn read(&mut self, c: &CellId) -> String {
            self.seen.push(format!("read({})", c));
            c.to_string()
        }
        fn field(&mut self, name: &str) -> String {
            self.seen.push(format!("field({})", name));
            name.to_string()
        }
        fn bin(&mut self, op: Bin, l: &str, r: &str) -> String {
            self.seen.push(format!("bin({:?}, {}, {})", op, l, r));
            format!("({} {} {})", l, ir::bin_name(op), r)
        }
        fn lam(&mut self, f: Fn, of: &str) -> String {
            self.seen.push(format!("lam({}, {})", ir::fn_name(&f), of));
            format!("({}, {})", ir::fn_name(&f), of)
        }
        fn keep(&mut self, p: &Pred, of: &str, to: &str) -> String {
            self.seen.push(format!("keep({}, {}, {})", p.field, of, to));
            format!("(keep {} {} {})", p.field, of, to)
        }
        fn state(&mut self, id: &CellId, _: &ir::Ty, _: &Val) -> String {
            self.seen.push(format!("state({})", id));
            format!("state({})", id)
        }
        fn derive(&mut self, id: &CellId, _: &ir::Ty, from: &str) -> String {
            self.seen.push(format!("derive({})", id));
            format!("derive({} = {})", id, from)
        }
        fn handler(&mut self, name: &str, _: &str, _: bool) -> String {
            self.seen.push(format!("handler({})", name));
            format!("handler({})", name)
        }
        fn file(&mut self, _: FileParts<'_>) -> String {
            self.seen.push("file".into());
            String::new()
        }
        fn tree(&mut self, _: &str) -> String {
            self.seen.push("tree".into());
            String::new()
        }
        fn stack(&mut self, _: &NodeId, _: Dir, _: SpaceRank, kids: &[Unit], _: &Style, _: Role) -> String {
            self.seen.push(format!("stack(kids={})", kids.len()));
            String::new()
        }
        fn text(&mut self, _: &NodeId, s: &str, _: &Style, _: Role) -> String {
            self.seen.push(format!("text({})", s));
            s.to_string()
        }
        fn button(&mut self, _: &NodeId, label: &str, _: &str, _: bool, _: &Style, _: Role) -> String {
            self.seen.push(format!("button({})", label));
            label.to_string()
        }
        fn checkout(&mut self, _: &NodeId, label: &str, _: &CellId, _: &Style, _: Role) -> String {
            self.seen.push(format!("checkout({})", label));
            label.to_string()
        }
        fn input(&mut self, _: &NodeId, binding: &str, _: &str, _: &Style, _: Role) -> String {
            self.seen.push(format!("input({})", binding));
            binding.to_string()
        }
        fn each(&mut self, _: &NodeId, src: &str, _: &str, _: &Style, _: Role) -> String {
            self.seen.push(format!("each({})", src));
            src.to_string()
        }
        fn img(&mut self, _: &NodeId, src: &str, _: &str, _: &Style, _: Role) -> String {
            self.seen.push(format!("img({})", src));
            src.to_string()
        }
        fn grid(&mut self, _: &NodeId, cols: usize, _: SpaceRank, kids: &[Unit], _: &Style, _: Role) -> String {
            self.seen.push(format!("grid({}, kids={})", cols, kids.len()));
            String::new()
        }
        fn screen(&mut self, _: &NodeId, routing: &str, kids: &[Unit], _: &Style) -> String {
            self.seen.push(format!("screen({}, kids={})", routing, kids.len()));
            String::new()
        }
        fn compute(&mut self, _: &NodeId, wg: u32, kids: &[Unit], _: &Style, _: Role) -> String {
            self.seen.push(format!("compute(wg={}, kids={})", wg, kids.len()));
            String::new()
        }
        fn buffer(&mut self, _: &NodeId, binding: &CellId, access: BufferAccess, _: &Style, _: Role) -> String {
            self.seen.push(format!("buffer({}, {:?})", binding, access));
            String::new()
        }
        fn set(&mut self, cell: &CellId, to: &Val) -> String {
            let target = self.read(cell);
            let val = self.lit(to);
            self.seen.push(format!("set({}, {})", target, val));
            String::new()
        }
        fn toggle(&mut self, p: &Path) -> String {
            let root = self.read(&p.root);
            self.seen.push(format!("toggle({})", root));
            String::new()
        }
        fn incr(&mut self, cell: &CellId) -> String {
            let target = self.read(cell);
            self.seen.push(format!("incr({})", target));
            String::new()
        }
        fn append(&mut self, list: &CellId, seq: &CellId, _: &[(String, String)], _: &[(String, String)]) -> String {
            self.seen.push(format!("append({}, {})", list, seq));
            String::new()
        }
        fn drop(&mut self, list: &CellId, key: &str) -> String {
            self.seen.push(format!("drop({}, {})", list, key));
            String::new()
        }
        fn patch(&mut self, p: &Path, to: &Val) -> String {
            let root = self.read(&p.root);
            let val = self.lit(to);
            self.seen.push(format!("patch({}, {})", root, val));
            String::new()
        }
        fn r#move(&mut self, from: &CellId, to: &CellId, key: &str, between: Option<&str>) -> String {
            self.seen.push(format!("move({}, {}, {}, {:?})", from, to, key, between));
            String::new()
        }
    }

    fn sample_app() -> App {
        use ir::*;
        let root_id = NodeId("root".into());
        App {
            v: 0,
            cells: vec![
                Cell {
                    id: CellId("title".into()),
                    ty: Ty::TStr,
                    init: Some(Val::VStr("hello".into())),
                    from: None,
                },
                Cell {
                    id: CellId("count".into()),
                    ty: Ty::TInt,
                    init: Some(Val::VInt(0)),
                    from: None,
                },
            ],
            edges: vec![],
            root: Node {
                id: root_id,
                k: NodeKind::NStack(
                    Dir::DH,
                    SpaceRank::Page,
                    vec![
                        ChildEntry {
                            id: NodeId("t".into()),
                            pos: "0".into(),
                            k: NodeKind::NText("title".into()),
                            style: Default::default(),
                            role: ir::Role::RNone,
                            x: None,
                            y: None,
                            w: None,
                            h: None,
                        },
                        ChildEntry {
                            id: NodeId("b".into()),
                            pos: "1".into(),
                            k: NodeKind::NButton(
                                "go".into(),
                                ActionData::AIncr(CellId("count".into())),
                            ),
                            style: Default::default(),
                            role: ir::Role::RNone,
                            x: None,
                            y: None,
                            w: None,
                            h: None,
                        },
                    ],
                ),
                style: Default::default(),
                role: ir::Role::RNone,
            },
            clock: None,
        }
    }

    #[test]
    fn walk_visits_every_constructor() {
        let doc = sample_app();
        let mut probe = Probe::new();
        let _ = app(&doc, &mut probe);
        let joined = probe.seen.join(", ");
        assert!(joined.contains("state"), "stated cells: {}", joined);
        assert!(joined.contains("stack"), "root stack: {}", joined);
        assert!(joined.contains("text"), "text child: {}", joined);
        assert!(joined.contains("button"), "button child: {}", joined);
        assert!(joined.contains("incr"), "button action: {}", joined);
        assert!(joined.contains("file"), "file composition: {}", joined);
    }
}
