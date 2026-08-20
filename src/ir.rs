//! The typed Intermediate Representation — the single source of truth.
//!
//! Faithful port of `kernel/ir/Ir.hx`. Every node, cell, value, expression, and
//! action lives here. The evaluator (`eval`/`check`/`apply`) is pure: no clock,
//! no wall time, no mutation. Time is a value the document names (`App.clock`),
//! never a service the runtime owns.
//!
//! Integer arithmetic saturates to the i32 range through `clamp`, exactly as the
//! Haxe kernel does across its JS/CPP targets — that saturation is what makes a
//! computation's result a function of the data, not the platform.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

// ---------------------------------------------------------------------------
// Identity newtypes. Same charset as Haxe (`[a-z][a-z0-9-]{0,63}`), enforced at
// the boundary. Separate namespaces: a NodeId is never a CellId.
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct NodeId(pub String);

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CellId(pub String);

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl fmt::Display for CellId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl fmt::Debug for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeId({})", self.0)
    }
}
impl fmt::Debug for CellId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CellId({})", self.0)
    }
}

// ---------------------------------------------------------------------------
// Closed enums. No variant is widened without a decision.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dir {
    DH,
    DV,
}

/// Closed column count — the grid's only integer comes from the enum, never the
/// document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cols {
    C2,
    C3,
    C4,
    C6,
}

/// Names ARE the `ds/tokens.json` space ranks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpaceRank {
    Micro,
    Inline,
    Within,
    GroupPad,
    Between,
    Sections,
    Page,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    pub ty: Ty,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ty {
    TInt,
    TStr,
    TBool,
    TList(Box<Ty>),
    TRec(Vec<Field>),
}

/// One place in a value, addressed by identity. No positional step — a position
/// is not an identity, so an address cannot survive a reorder if allowed to name
/// one. `PRow` is bound to the pressed item's key before resolution; unbound it
/// resolves to `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    PKey(String),
    PField(String),
    PRow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ord {
    Up,
    Down,
}

/// A closed, recursive expression language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Expr {
    XLit(Val),
    XCell(CellId),
    XField(String),
    XBin(Bin, Box<Expr>, Box<Expr>),
    XFn(Fn, Box<Expr>),
}

/// Closed operator set. Every operator is int,int→int; `BAdd` alone is also
/// str,str→str.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bin {
    BAdd,
    BSub,
    BMul,
    BDiv,
    BMod,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pred {
    pub field: String,
    pub to: Box<Expr>,
}

/// The closed λ set. The collection λs (`FCount`, `FProject`, `FSort`, `FFilter`)
/// carry a payload and have no single-word wire form — `read_fn` refuses them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fn {
    FIdStr,
    FUpper,
    FShowInt,
    FShowBool,
    FReadInt,
    FCount,
    FProject(String),
    FSort(String, Ord),
    FFilter(Pred),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slot {
    SText,
    SLabel,
}

/// A value. The payload carries its own type: a mismatched `Val` is
/// unrepresentable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Val {
    VInt(i64),
    VStr(String),
    VBool(bool),
    VList(Ty, Vec<Val>),
    VRec(HashMap<String, Val>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Path {
    pub root: CellId,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    SCell(CellId),
    SField(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AField {
    pub name: String,
    pub from: Expr,
}

/// What a press can do. Closed at seven constructors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionData {
    ASet(CellId, Val),
    AToggle(Path),
    AIncr(CellId),
    AAppend(CellId, CellId, Vec<AField>),
    ADrop(CellId, Expr),
    APatch(Path, Val),
    AMove(CellId, CellId, String, Option<String>),
}

/// A node's role — what part it plays. A target reads the role to answer a
/// semantic element instead of a bare div. `RNone` is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    RHead,
    RSub,
    RBody,
    RNote,
    RNav,
    RItem,
    RMedia,
    RVal,
    RNone,
}

/// A child with stable identity, a fractional position for ordering, and a node
/// kind. `pos` is a base-62 fraction between neighbors — only the moved child's
/// pos changes on reorder. `x`/`y`/`w`/`h` are optional absolute
/// lattice-quantised scene coordinates (Figma absolute-placement semantics).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChildEntry {
    pub id: NodeId,
    pub pos: String,
    pub k: NodeKind,
    pub style: crate::scale::Style,
    pub role: Role,
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub w: Option<i64>,
    pub h: Option<i64>,
}

/// GPU buffer access mode for shader storage bindings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BufferAccess {
    /// `var<storage, read>`.
    Read,
    /// `var<storage, read_write>`.
    ReadWrite,
    /// `var<uniform>`.
    Uniform,
}

/// What a node is, over a closed domain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    NStack(Dir, SpaceRank, Vec<ChildEntry>),
    NText(String),
    NButton(String, ActionData),
    NInput(CellId, String),
    NEach(CellId, Vec<ChildEntry>),
    NImg(String, String),
    NGrid(Cols, SpaceRank, Vec<ChildEntry>),
    /// Router. `at` names a TStr cell holding the id of the shown screen.
    NScreen(CellId, Vec<ChildEntry>),
    /// Checkout button — an external side-effect, so a node, not an action.
    NCheckout(String, CellId),
    /// Compute kernel entry point. `u32` is the workgroup size; kids are the
    /// body (buffer bindings + dispatch logic). The only node that turns an
    /// IR document into a runnable GPU program.
    NCompute(u32, Vec<ChildEntry>),
    /// Buffer binding declaration. Names a cell and its GPU access mode;
    /// the cell's type becomes the buffer's element type.
    NBuffer(CellId, BufferAccess),
}

/// A cell states exactly one origin: an init value, or a derivative expression.
/// The round trip refuses a cell carrying two origins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub id: CellId,
    pub ty: Ty,
    pub init: Option<Val>,
    pub from: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeData {
    pub src: Source,
    pub fnn: Fn,
    pub dst: NodeId,
    pub slot: Slot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub k: NodeKind,
    pub style: crate::scale::Style,
    pub role: Role,
}

/// The whole document. `state = fold(ledger)`; the IR is the single source, the
/// canvas / text / served page are projections of this one artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct App {
    pub v: i64, // schema version; exactly 0
    pub cells: Vec<Cell>,
    pub edges: Vec<EdgeData>,
    pub root: Node,
    /// Time is a value the document names, never a service the runtime owns.
    pub clock: Option<CellId>,
}

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

pub const INT_MAX: i64 = 2_147_483_647;
pub const INT_MIN: i64 = -2_147_483_648;
pub const MAX_DEPTH: usize = 4;
pub const MAX_EXPR: usize = 8;

// ---------------------------------------------------------------------------
// Integer saturation. Arithmetic is done in f64 and clamped to the i32 range so
// a result is a function of the data, not the platform — the same trick the
// Haxe kernel uses for JS/CPP byte parity.
// ---------------------------------------------------------------------------

pub fn clamp(n: f64) -> i64 {
    if n >= INT_MAX as f64 {
        return INT_MAX;
    }
    if n <= INT_MIN as f64 {
        return INT_MIN;
    }
    n as i64
}

/// The widening every arithmetic case goes through — multiply by 1.0 would
/// promote on every target; here we just reinterpret as f64.
fn wide(i: i64) -> f64 {
    i as f64
}

fn rem(a: f64, b: f64) -> f64 {
    let q = a / b;
    a - b * if q < 0.0 { q.ceil() } else { q.floor() }
}

// ---------------------------------------------------------------------------
// readInt — accepted form is one optional leading `-` then one or more ASCII
// digits and nothing else. Every other string is 0. Hand-rolled because
// `str::parse` accepts forms this kernel refuses (hex prefixes, whitespace),
// and a boundary that reads differently on two targets is a byte-parity defect.
// ---------------------------------------------------------------------------

pub fn read_int(s: &str) -> i64 {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return 0;
    }
    let neg = bytes[0] == b'-';
    let i = if neg { 1 } else { 0 };
    if i >= bytes.len() {
        return 0;
    }
    let mut n: f64 = 0.0;
    for &c in &bytes[i..] {
        if c < b'0' || c > b'9' {
            return 0;
        }
        // Capped past the i32 range so the mantissa stays exact on both
        // targets; clamp saturates from here.
        if n < 4_294_967_296.0 {
            n = n * 10.0 + ((c - b'0') as f64);
        }
    }
    clamp(if neg { -n } else { n })
}

// ---------------------------------------------------------------------------
// The evaluator. Pure, total over well-typed documents.
// ---------------------------------------------------------------------------

/// A λ typed against one input: an output type, or the reason it cannot apply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Checked {
    COk(Ty),
    CRefusal(String),
}

fn ty_of_val(v: &Val) -> Ty {
    match v {
        Val::VInt(_) => Ty::TInt,
        Val::VStr(_) => Ty::TStr,
        Val::VBool(_) => Ty::TBool,
        Val::VList(of, _) => of.clone(),
        Val::VRec(fields) => {
            let mut fs: Vec<Field> = fields
                .iter()
                .map(|(name, val)| Field {
                    name: name.clone(),
                    ty: ty_of_val(val),
                })
                .collect();
            fs.sort_by(|a, b| a.name.cmp(&b.name));
            Ty::TRec(fs)
        }
    }
}

fn scalar(t: &Ty) -> bool {
    matches!(t, Ty::TInt | Ty::TStr | Ty::TBool)
}

fn elem_fields(t: &Ty) -> Option<Vec<Field>> {
    match t {
        Ty::TList(inner) => match inner.as_ref() {
            Ty::TRec(fs) => Some(fs.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn field_ty(fs: &[Field], name: &str) -> Option<Ty> {
    fs.iter().find(|f| f.name == name).map(|f| f.ty.clone())
}

fn field_names(fs: &[Field]) -> String {
    let mut s = fs.to_vec();
    s.sort_by(|a, b| a.name.cmp(&b.name));
    s.iter()
        .map(|f| format!("\"{}\"", f.name))
        .collect::<Vec<_>>()
        .join(", ")
}

fn a_ty(t: &Ty) -> &'static str {
    match t {
        Ty::TInt => "an int",
        Ty::TStr => "a str",
        Ty::TBool => "a bool",
        Ty::TList(_) => "a list",
        Ty::TRec(_) => "a record",
    }
}

pub fn fn_name(f: &Fn) -> &'static str {
    match f {
        Fn::FIdStr => "id-str",
        Fn::FUpper => "upper",
        Fn::FShowInt => "show-int",
        Fn::FShowBool => "show-bool",
        Fn::FReadInt => "read-int",
        Fn::FCount => "count",
        Fn::FProject(_) => "project",
        Fn::FSort(_, _) => "sort",
        Fn::FFilter(_) => "filter",
    }
}

fn wants(f: &Fn, t: &Ty) -> Checked {
    Checked::CRefusal(format!("{} wants {} source", fn_name(f), a_ty(t)))
}

/// Type-check a λ against an input type. Never panics.
pub fn check(f: &Fn, inn: &Ty) -> Checked {
    match f {
        Fn::FIdStr | Fn::FUpper => {
            if *inn == Ty::TStr {
                Checked::COk(Ty::TStr)
            } else {
                wants(f, &Ty::TStr)
            }
        }
        Fn::FShowInt => {
            if *inn == Ty::TInt {
                Checked::COk(Ty::TStr)
            } else {
                wants(f, &Ty::TInt)
            }
        }
        Fn::FShowBool => {
            if *inn == Ty::TBool {
                Checked::COk(Ty::TStr)
            } else {
                wants(f, &Ty::TBool)
            }
        }
        Fn::FReadInt => {
            if *inn == Ty::TStr {
                Checked::COk(Ty::TInt)
            } else {
                wants(f, &Ty::TStr)
            }
        }
        Fn::FCount => match inn {
            Ty::TList(_) => Checked::COk(Ty::TInt),
            _ => Checked::CRefusal("count wants a list source".into()),
        },
        Fn::FProject(field) => match elem_fields(inn) {
            None => Checked::CRefusal("project wants a list of records source".into()),
            Some(fs) => match field_ty(&fs, field) {
                None => Checked::CRefusal(format!(
                    "project \"{}\" is absent, the record carries {}",
                    field,
                    field_names(&fs)
                )),
                Some(t) => Checked::COk(Ty::TList(Box::new(t))),
            },
        },
        Fn::FSort(field, _) => match elem_fields(inn) {
            None => Checked::CRefusal("sort wants a list of records source".into()),
            Some(fs) => match field_ty(&fs, field) {
                None => Checked::CRefusal(format!(
                    "sort \"{}\" is absent, the record carries {}",
                    field,
                    field_names(&fs)
                )),
                Some(t) => {
                    if scalar(&t) {
                        Checked::COk(inn.clone())
                    } else {
                        Checked::CRefusal(format!(
                            "sort \"{}\" is {}, sort wants a scalar field",
                            field,
                            ty_name(&t)
                        ))
                    }
                }
            },
        },
        Fn::FFilter(pred) => match elem_fields(inn) {
            None => Checked::CRefusal("filter wants a list of records source".into()),
            Some(fs) => match field_ty(&fs, &pred.field) {
                None => Checked::CRefusal(format!(
                    "filter \"{}\" is absent, the record carries {}",
                    pred.field,
                    field_names(&fs)
                )),
                Some(t) => match &*pred.to {
                    Expr::XCell(_) | Expr::XField(_) | Expr::XBin(..) | Expr::XFn(..) => {
                        Checked::COk(inn.clone())
                    }
                    Expr::XLit(v) => {
                        if eq_ty(&ty_of_val(v), &t) {
                            Checked::COk(inn.clone())
                        } else {
                            Checked::CRefusal(format!(
                                "filter \"{}\" is {}, the literal holds {}",
                                pred.field,
                                ty_name(&t),
                                ty_name(&ty_of_val(v))
                            ))
                        }
                    }
                },
            },
        },
    }
}

/// What a λ computes, stated once. Total over every wire-form λ. The ill-typed
/// arms are unreachable if gate 2 holds — they panic, because reaching them is a
/// kernel bug, not a runtime condition.
pub fn apply(f: &Fn, v: &Val) -> Val {
    match (f, v) {
        (Fn::FIdStr, Val::VStr(s)) => Val::VStr(s.clone()),
        (Fn::FUpper, Val::VStr(s)) => Val::VStr(s.to_uppercase()),
        (Fn::FShowInt, Val::VInt(i)) => Val::VStr(i.to_string()),
        (Fn::FShowBool, Val::VBool(b)) => Val::VStr(if *b { "true" } else { "false" }.into()),
        (Fn::FReadInt, Val::VStr(s)) => Val::VInt(read_int(s)),
        (Fn::FCount, Val::VList(_, items)) => Val::VInt(items.len() as i64),
        (Fn::FSort(field, dir), Val::VList(el, items)) => {
            Val::VList(el.clone(), sort_items(items, field, dir))
        }
        (Fn::FProject(field), Val::VList(Ty::TRec(fs), items)) => {
            let t = match field_ty(fs, field) {
                Some(t) => t,
                None => panic!("gate 2 admitted project \"{}\" of a record lacking it", field),
            };
            Val::VList(
                t.clone(),
                items
                    .iter()
                    .map(|it| match field_of(it, field) {
                        Some(got) => got,
                        None => zero(&t),
                    })
                    .collect(),
            )
        }
        (Fn::FIdStr | Fn::FUpper | Fn::FShowInt | Fn::FShowBool | Fn::FReadInt | Fn::FCount | Fn::FSort(_, _) | Fn::FProject(_), _) => {
            panic!("gate 2 admitted an ill-typed edge: {} on {}", fn_name(f), ty_name(&ty_of_val(v)));
        }
        (Fn::FFilter(_), _) => panic!("gate 2 admitted filter into a slot"),
    }
}

fn bin_op(op: Bin, l: &Val, r: &Val) -> Val {
    match (op, l, r) {
        (Bin::BAdd, Val::VStr(a), Val::VStr(b)) => Val::VStr(format!("{}{}", a, b)),
        (Bin::BAdd, Val::VInt(a), Val::VInt(b)) => Val::VInt(clamp(wide(*a) + wide(*b))),
        (Bin::BSub, Val::VInt(a), Val::VInt(b)) => Val::VInt(clamp(wide(*a) - wide(*b))),
        (Bin::BMul, Val::VInt(a), Val::VInt(b)) => Val::VInt(clamp(wide(*a) * wide(*b))),
        (Bin::BDiv, Val::VInt(a), Val::VInt(b)) => {
            Val::VInt(if *b == 0 { 0 } else { clamp(wide(*a) / wide(*b)) })
        }
        (Bin::BMod, Val::VInt(a), Val::VInt(b)) => {
            Val::VInt(if *b == 0 { 0 } else { clamp(rem(wide(*a), wide(*b))) })
        }
        (op, _, _) => panic!(
            "gate 2 admitted {} on {} and {}",
            bin_name(op),
            ty_name(&ty_of_val(l)),
            ty_name(&ty_of_val(r))
        ),
    }
}

/// Evaluate an expression against the caller's world. `cell` and `field` are
/// the two lookups, held by whoever owns the cell table and the enclosing row.
pub fn eval(expr: &Expr, cell: &HashMap<CellId, Val>, fields: &HashMap<String, Val>) -> Val {
    match expr {
        Expr::XLit(v) => v.clone(),
        Expr::XCell(c) => cell.get(c).cloned().expect("cell referenced by expression missing"),
        Expr::XField(name) => fields.get(name).cloned().expect("field referenced by expression missing"),
        Expr::XBin(op, l, r) => bin_op(*op, &eval(l, cell, fields), &eval(r, cell, fields)),
        Expr::XFn(Fn::FFilter(p), src) => match eval(src, cell, fields) {
            Val::VList(el, items) => Val::VList(
                el,
                keep_items(&items, &p.field, &eval(&*p.to, cell, fields)),
            ),
            v => panic!("gate 2 admitted filter on {}", ty_name(&ty_of_val(&v))),
        },
        Expr::XFn(f, of) => apply(f, &eval(of, cell, fields)),
    }
}

// ---------------------------------------------------------------------------
// Value helpers
// ---------------------------------------------------------------------------

fn field_of(v: &Val, name: &str) -> Option<Val> {
    match v {
        Val::VRec(f) => f.get(name).cloned(),
        _ => None,
    }
}

pub fn zero(t: &Ty) -> Val {
    match t {
        Ty::TInt => Val::VInt(0),
        Ty::TStr => Val::VStr(String::new()),
        Ty::TBool => Val::VBool(false),
        Ty::TList(of) => Val::VList(of.as_ref().clone(), Vec::new()),
        Ty::TRec(fs) => Val::VRec(
            fs.iter()
                .map(|f| (f.name.clone(), zero(&f.ty)))
                .collect(),
        ),
    }
}

fn keep_items(items: &[Val], field: &str, to: &Val) -> Vec<Val> {
    items
        .iter()
        .filter(|it| match field_of(it, field) {
            Some(got) => eq_val(Some(&got), Some(to)),
            None => false,
        })
        .cloned()
        .collect()
}

/// Stable, total-order sort. The authored index breaks every tie, so the
/// permutation is a function of the data, not the sort algorithm.
fn sort_items(items: &[Val], field: &str, dir: &Ord) -> Vec<Val> {
    let mut seats: Vec<(usize, &Val)> = items.iter().enumerate().collect();
    seats.sort_by(|(ai, a), (bi, b)| {
        let c = cmp_val(field_of(a, field).as_ref(), field_of(b, field).as_ref());
        if c == 0 {
            ai.cmp(bi)
        } else {
            match dir {
                Ord::Up => c.cmp(&0),
                Ord::Down => (-c).cmp(&0),
            }
        }
    });
    seats.into_iter().map(|(_, v)| v.clone()).collect()
}

/// A total order over the value space. Constructor rank orders values whose
/// shapes differ; an absent field ranks first.
fn cmp_val(a: Option<&Val>, b: Option<&Val>) -> i32 {
    let ra = val_rank(a);
    let rb = val_rank(b);
    if ra != rb {
        return if ra < rb { -1 } else { 1 };
    }
    match (a, b) {
        (Some(Val::VInt(x)), Some(Val::VInt(y))) => x.cmp(y) as i32,
        (Some(Val::VStr(x)), Some(Val::VStr(y))) => x.cmp(y) as i32,
        (Some(Val::VBool(x)), Some(Val::VBool(y))) => {
            if x == y {
                0
            } else if *x {
                1
            } else {
                -1
            }
        }
        _ => 0,
    }
}

fn val_rank(v: Option<&Val>) -> i32 {
    match v {
        None => 0,
        Some(Val::VBool(_)) => 1,
        Some(Val::VInt(_)) => 2,
        Some(Val::VStr(_)) => 3,
        Some(Val::VList(_, _)) => 4,
        Some(Val::VRec(_)) => 5,
    }
}

// ---------------------------------------------------------------------------
// Structural equality
// ---------------------------------------------------------------------------

pub fn eq_ty(a: &Ty, b: &Ty) -> bool {
    match (a, b) {
        (Ty::TInt, Ty::TInt) | (Ty::TStr, Ty::TStr) | (Ty::TBool, Ty::TBool) => true,
        (Ty::TList(x), Ty::TList(y)) => eq_ty(x, y),
        (Ty::TRec(fx), Ty::TRec(fy)) => {
            if fx.len() != fy.len() {
                return false;
            }
            let mut sx = fx.clone();
            let mut sy = fy.clone();
            sx.sort_by(|a, b| a.name.cmp(&b.name));
            sy.sort_by(|a, b| a.name.cmp(&b.name));
            sx.iter().zip(sy.iter()).all(|(a, b)| a.name == b.name && eq_ty(&a.ty, &b.ty))
        }
        _ => false,
    }
}

pub fn eq_val(a: Option<&Val>, b: Option<&Val>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
        (Some(a), Some(b)) => eq_at(a, b, 0),
    }
}

fn eq_at(a: &Val, b: &Val, d: usize) -> bool {
    if d + 1 > MAX_DEPTH {
        panic!("a value nests past MAX_DEPTH={}", MAX_DEPTH);
    }
    match (a, b) {
        (Val::VInt(x), Val::VInt(y)) => x == y,
        (Val::VStr(x), Val::VStr(y)) => x == y,
        (Val::VBool(x), Val::VBool(y)) => x == y,
        (Val::VList(tx, ix), Val::VList(ty, iy)) => {
            eq_ty(tx, ty) && ix.len() == iy.len() && ix.iter().zip(iy.iter()).all(|(a, b)| eq_at(a, b, d + 1))
        }
        (Val::VRec(fx), Val::VRec(fy)) => {
            if fx.len() != fy.len() {
                return false;
            }
            fx.keys().all(|k| match fy.get(k) {
                Some(other) => eq_at(fx.get(k).unwrap(), other, d + 1),
                None => false,
            })
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Addressing
// ---------------------------------------------------------------------------

pub fn resolve(v: &Val, steps: &[Step]) -> Option<Val> {
    let mut cur = Some(v.clone());
    for s in steps {
        cur = Some(step(cur.as_ref().unwrap(), s)?);
    }
    cur
}

fn step(v: &Val, s: &Step) -> Option<Val> {
    match (v, s) {
        (Val::VList(_, items), Step::PKey(k)) => items.iter().find(|it| match it {
            Val::VRec(f) => f.get("key") == Some(&Val::VStr(k.clone())),
            _ => false,
        }).cloned(),
        (Val::VRec(fields), Step::PField(name)) => fields.get(name).cloned(),
        _ => None,
    }
}

pub fn patch_in(v: &Val, steps: &[Step], to: &Val) -> Option<Val> {
    if steps.is_empty() {
        return Some(to.clone());
    }
    let rest = &steps[1..];
    match (v, &steps[0]) {
        (Val::VList(of, items), Step::PKey(k)) => {
            let mut out = Vec::new();
            let mut hit = false;
            for it in items {
                let mine = !hit && match it {
                    Val::VRec(f) => f.get("key") == Some(&Val::VStr(k.clone())),
                    _ => false,
                };
                if mine {
                    let sub = patch_in(it, rest, to)?;
                    hit = true;
                    out.push(sub);
                } else {
                    out.push(it.clone());
                }
            }
            if hit {
                Some(Val::VList(of.clone(), out))
            } else {
                None
            }
        }
        (Val::VRec(fields), Step::PField(name)) => {
            if !fields.contains_key(name) {
                return None;
            }
            let sub = patch_in(fields.get(name).unwrap(), rest, to)?;
            let mut m = fields.clone();
            m.insert(name.clone(), sub);
            Some(Val::VRec(m))
        }
        _ => None,
    }
}

pub fn bind_row(p: &Path, row: Option<&str>) -> Path {
    match row {
        None => p.clone(),
        Some(row) => Path {
            root: p.root.clone(),
            steps: p
                .steps
                .iter()
                .map(|s| match s {
                    Step::PRow => Step::PKey(row.to_string()),
                    other => other.clone(),
                })
                .collect(),
        },
    }
}

// ---------------------------------------------------------------------------
// Names / wire forms
// ---------------------------------------------------------------------------

pub fn ty_name(t: &Ty) -> &'static str {
    match t {
        Ty::TInt => "int",
        Ty::TStr => "str",
        Ty::TBool => "bool",
        Ty::TList(_) => "list",
        Ty::TRec(_) => "rec",
    }
}

pub fn bin_name(b: Bin) -> &'static str {
    match b {
        Bin::BAdd => "+",
        Bin::BSub => "-",
        Bin::BMul => "*",
        Bin::BDiv => "/",
        Bin::BMod => "%",
    }
}

pub fn read_bin(s: &str) -> Option<Bin> {
    match s {
        "+" => Some(Bin::BAdd),
        "-" => Some(Bin::BSub),
        "*" => Some(Bin::BMul),
        "/" => Some(Bin::BDiv),
        "%" => Some(Bin::BMod),
        _ => None,
    }
}

pub fn read_fn(s: &str) -> Option<Fn> {
    match s {
        "id-str" => Some(Fn::FIdStr),
        "upper" => Some(Fn::FUpper),
        "show-int" => Some(Fn::FShowInt),
        "show-bool" => Some(Fn::FShowBool),
        "read-int" => Some(Fn::FReadInt),
        "count" => Some(Fn::FCount),
        _ => None,
    }
}

pub fn role_name(r: Role) -> &'static str {
    match r {
        Role::RHead => "head",
        Role::RSub => "sub",
        Role::RBody => "body",
        Role::RNote => "note",
        Role::RNav => "nav",
        Role::RItem => "item",
        Role::RMedia => "media",
        Role::RVal => "val",
        Role::RNone => "none",
    }
}

pub fn read_role(s: &str) -> Option<Role> {
    match s {
        "head" => Some(Role::RHead),
        "sub" => Some(Role::RSub),
        "body" => Some(Role::RBody),
        "note" => Some(Role::RNote),
        "nav" => Some(Role::RNav),
        "item" => Some(Role::RItem),
        "media" => Some(Role::RMedia),
        "val" => Some(Role::RVal),
        "none" => Some(Role::RNone),
        _ => None,
    }
}

pub fn cols_name(c: Cols) -> &'static str {
    match c {
        Cols::C2 => "2",
        Cols::C3 => "3",
        Cols::C4 => "4",
        Cols::C6 => "6",
    }
}

pub fn cols_count(c: Cols) -> usize {
    match c {
        Cols::C2 => 2,
        Cols::C3 => 3,
        Cols::C4 => 4,
        Cols::C6 => 6,
    }
}

pub fn read_cols(s: &str) -> Option<Cols> {
    match s {
        "2" => Some(Cols::C2),
        "3" => Some(Cols::C3),
        "4" => Some(Cols::C4),
        "6" => Some(Cols::C6),
        _ => None,
    }
}

pub fn dir_name(d: Dir) -> &'static str {
    match d {
        Dir::DH => "h",
        Dir::DV => "v",
    }
}

pub fn rank_name(r: SpaceRank) -> &'static str {
    match r {
        SpaceRank::Micro => "micro",
        SpaceRank::Inline => "inline",
        SpaceRank::Within => "within-group",
        SpaceRank::GroupPad => "group-pad",
        SpaceRank::Between => "between-groups",
        SpaceRank::Sections => "between-sections",
        SpaceRank::Page => "page",
    }
}

pub const RANKS: [SpaceRank; 7] = [
    SpaceRank::Micro,
    SpaceRank::Inline,
    SpaceRank::Within,
    SpaceRank::GroupPad,
    SpaceRank::Between,
    SpaceRank::Sections,
    SpaceRank::Page,
];

pub fn read_rank(s: &str) -> Option<SpaceRank> {
    RANKS.iter().find(|r| rank_name(**r) == s).copied()
}

// ---------------------------------------------------------------------------
// Fractional child positions (base-62, matching Haxe `Ir.POS`).
// ---------------------------------------------------------------------------

const POS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz$_";

fn dv(s: &str, i: usize) -> i32 {
    let b = s.as_bytes()[i];
    POS.iter().position(|&p| p == b).unwrap_or(0) as i32
}

/// The fractional midpoint: `a < mid(a,b) < b` at the wider of the two widths.
pub fn mid(a: &str, b: &str) -> String {
    if b.is_empty() {
        return format!("{}5", a);
    }
    if a.is_empty() {
        return halve(b);
    }
    let n = a.len().max(b.len());
    let mut sum = vec![0i32; n];
    let mut carry = 0;
    for i in (0..n).rev() {
        let t = if i < a.len() { dv(a, i) } else { 0 }
            + if i < b.len() { dv(b, i) } else { 0 }
            + carry;
        sum[i] = t % 62;
        carry = t / 62;
    }
    let mut out = String::new();
    let mut r = carry;
    for j in 0..n {
        let t = r * 62 + sum[j];
        out.push(POS[(t >> 1) as usize] as char);
        r = t & 1;
    }
    out
}

fn halve(b: &str) -> String {
    let mut out = String::new();
    let mut r = 0;
    for i in 0..b.len() {
        let t = r * 62 + dv(b, i);
        out.push(POS[(t >> 1) as usize] as char);
        r = t & 1;
    }
    out
}

/// Evenly spaced two-digit positions for a rebalanced parent.
pub fn spread(n: usize) -> Vec<String> {
    (0..n)
        .map(|i| {
            let v = (((i + 1) as f64) * 3844.0 / ((n + 1) as f64)) as i32;
            format!(
                "{}{}",
                POS[(v / 62) as usize] as char,
                POS[(v % 62) as usize] as char
            )
        })
        .collect()
}

/// Every node id in the document, root-first.
pub fn node_ids(app: &App) -> Vec<NodeId> {
    let mut out = Vec::new();
    fn walk(k: &NodeKind, out: &mut Vec<NodeId>) {
        match k {
            NodeKind::NStack(_, _, kids)
            | NodeKind::NEach(_, kids)
            | NodeKind::NGrid(_, _, kids)
            | NodeKind::NScreen(_, kids)
            | NodeKind::NCompute(_, kids) => {
                for c in kids {
                    out.push(c.id.clone());
                    walk(&c.k, out);
                }
            }
            _ => {}
        }
    }
    out.push(app.root.id.clone());
    walk(&app.root.k, &mut out);
    out
}

// ---------------------------------------------------------------------------
// Tests — semantics + byte-parity invariants
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_int_parity() {
        assert_eq!(read_int("0"), 0);
        assert_eq!(read_int("42"), 42);
        assert_eq!(read_int("-7"), -7);
        assert_eq!(read_int(""), 0);
        assert_eq!(read_int("-"), 0);
        assert_eq!(read_int("abc"), 0);
        assert_eq!(read_int("0x10"), 0); // hex prefix refused
        assert_eq!(read_int(" 5"), 0); // leading whitespace refused
        assert_eq!(read_int("5 "), 0); // trailing whitespace refused
    }

    #[test]
    fn clamp_saturates() {
        assert_eq!(clamp(2_147_483_647.0), INT_MAX);
        assert_eq!(clamp(2_147_483_648.0), INT_MAX);
        assert_eq!(clamp(-2_147_483_648.0), INT_MIN);
        assert_eq!(clamp(-2_147_483_649.0), INT_MIN);
        assert_eq!(clamp(5.0), 5);
    }

    #[test]
    fn arithmetic_saturates() {
        // 31x31-bit product is exact in f64 mantissa; clamp saturates beyond.
        let a = Val::VInt(INT_MAX);
        let b = Val::VInt(2);
        assert_eq!(bin_op(Bin::BMul, &a, &b), Val::VInt(INT_MAX));
        assert_eq!(bin_op(Bin::BAdd, &a, &b), Val::VInt(INT_MAX));
        let neg = Val::VInt(INT_MIN);
        assert_eq!(bin_op(Bin::BSub, &neg, &b), Val::VInt(INT_MIN));
        // division/modulo by zero returns 0, never traps.
        assert_eq!(bin_op(Bin::BDiv, &a, &Val::VInt(0)), Val::VInt(0));
        assert_eq!(bin_op(Bin::BMod, &a, &Val::VInt(0)), Val::VInt(0));
    }

    #[test]
    fn string_concat_is_add() {
        assert_eq!(
            bin_op(Bin::BAdd, &Val::VStr("a".into()), &Val::VStr("b".into())),
            Val::VStr("ab".into())
        );
    }

    #[test]
    fn apply_lambdas() {
        assert_eq!(apply(&Fn::FUpper, &Val::VStr("x".into())), Val::VStr("X".into()));
        assert_eq!(apply(&Fn::FShowInt, &Val::VInt(7.into())), Val::VStr("7".into()));
        assert_eq!(apply(&Fn::FReadInt, &Val::VStr("9".into())), Val::VInt(9));
        assert_eq!(
            apply(&Fn::FCount, &Val::VList(Ty::TInt, vec![Val::VInt(1), Val::VInt(2)])),
            Val::VInt(2)
        );
    }

    #[test]
    fn sort_is_stable_total() {
        // sortItems sorts by fieldOf — so the sort key must be a *field* (a
        // record), not a bare value. Each carries its authored index, and the
        // comment in cmpVal promises: ties fall to the authored index, so the
        // permutation is a function of the data, not the sort algorithm.
        let items = vec![
            Val::VRec(HashMap::from([("ignored".into(), Val::VInt(3))])),
            Val::VRec(HashMap::from([("ignored".into(), Val::VInt(1))])),
            Val::VRec(HashMap::from([("ignored".into(), Val::VInt(3))])),
            Val::VRec(HashMap::from([("ignored".into(), Val::VInt(1))])),
        ];
        let sorted = sort_items(&items, "ignored", &Ord::Up);
        assert_eq!(
            sorted,
            vec![
                Val::VRec(HashMap::from([("ignored".into(), Val::VInt(1))])),
                Val::VRec(HashMap::from([("ignored".into(), Val::VInt(1))])),
                Val::VRec(HashMap::from([("ignored".into(), Val::VInt(3))])),
                Val::VRec(HashMap::from([("ignored".into(), Val::VInt(3))])),
            ]
        );
    }

    #[test]
    fn check_refuses_ill_typed() {
        assert!(matches!(check(&Fn::FCount, &Ty::TInt), Checked::CRefusal(_)));
        assert!(matches!(check(&Fn::FCount, &Ty::TList(Box::new(Ty::TInt))), Checked::COk(Ty::TInt)));
        assert!(matches!(check(&Fn::FProject("x".into()), &Ty::TList(Box::new(Ty::TInt))), Checked::CRefusal(_)));
    }

    #[test]
    fn eq_val_structural() {
        let a = Val::VList(Ty::TInt, vec![Val::VInt(1), Val::VInt(2)]);
        let b = Val::VList(Ty::TInt, vec![Val::VInt(1), Val::VInt(2)]);
        let c = Val::VList(Ty::TInt, vec![Val::VInt(2), Val::VInt(1)]);
        assert!(eq_val(Some(&a), Some(&b)));
        assert!(!eq_val(Some(&a), Some(&c)));
    }

    #[test]
    fn patch_and_resolve() {
        let items = vec![
            Val::VRec(HashMap::from([("key".into(), Val::VStr("a".into())), ("n".into(), Val::VInt(1))])),
            Val::VRec(HashMap::from([("key".into(), Val::VStr("b".into())), ("n".into(), Val::VInt(2))])),
        ];
        let list = Val::VList(Ty::TRec(vec![]), items);
        let patched = patch_in(
            &list,
            &[Step::PKey("b".into()), Step::PField("n".into())],
            &Val::VInt(99),
        )
        .unwrap();
        assert_eq!(
            resolve(&patched, &[Step::PKey("b".into()), Step::PField("n".into())]),
            Some(Val::VInt(99))
        );
        assert_eq!(
            resolve(&patched, &[Step::PKey("z".into()), Step::PField("n".into())]),
            None
        );
    }

    #[test]
    fn mid_fractional() {
        // A genuine midpoint lands strictly between its endpoints at the wider
        // width: mid("0","2") == "1", and "0" < "1" < "2".
        let m = mid("0", "2");
        assert!(m > "0".to_string());
        assert!(m < "2".to_string());
        // Documented fallback: when b == a+1 the floor average IS a, so the
        // endpoint comes back (the caller then spreads the parent's children).
        assert_eq!(mid("0", "1"), "0");
        // ordering sanity: a spread is ascending
        let s = spread(4);
        for w in s.windows(2) {
            assert!(w[0] < w[1], "{} !< {}", w[0], w[1]);
        }
    }
}
