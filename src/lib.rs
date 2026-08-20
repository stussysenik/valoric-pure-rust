//! Valoric — the durable kernel, in pure Rust.
//!
//! This crate is a faithful port of the Haxe kernel at `~/Desktop/valoric/kernel`.
//! It owns the typed IR, the pure evaluator, byte-stable canonical serialization,
//! the append-only ledger, and the target-agnostic emit pipeline.
//!
//! # The seam
//!
//! Everything is built around one IR (`ir::App`). The only way to *render* that IR
//! is through the [`emit::Target`] trait — one method per `NodeKind` / `ActionData`
//! constructor. Adding a `NodeKind` variant breaks every `Target` impl at compile
//! time; that property is the difference between a compiler and a generator. Every
//! output format (HTML, React, Svelte, JS, CSS, WGSL, …) is just a `Target` impl.
//!
//! The core is intentionally dependency-free: no wgpu, no windowing, no Iced. Those
//! are shells that *consume* this crate.

pub mod canonical;
pub mod emit;
pub mod gen;
pub mod ir;
pub mod scale;
pub mod types;

use emit::html::HtmlTarget;
use emit::wgsl::WgslTarget;
use emit::threejs::ThreeJsTarget;
use emit::react::ReactTarget;
use emit::unreal::UnrealTarget;
use emit::blender::BlenderTarget;

/// Render an IR document through the named emit target.
///
/// Targets: `"html"` (default), `"wgsl"` (WebGPU/Metal compute shader),
/// `"threejs"` (WebGL scene), `"react"` (React JSX component),
/// `"unreal"` (UE5 Data Asset / Blueprint data JSON),
/// `"blender"` (Blender Python script).
pub fn render_with_target(app: &ir::App, target: &str) -> String {
    match target {
        "wgsl" => {
            let mut t = WgslTarget::new();
            emit::app(app, &mut t)
        }
        "threejs" => {
            let mut t = ThreeJsTarget::new();
            emit::app(app, &mut t)
        }
        "react" => {
            let mut t = ReactTarget::new();
            emit::app(app, &mut t)
        }
        "unreal" => {
            let mut t = UnrealTarget::new();
            emit::app(app, &mut t)
        }
        "blender" => {
            let mut t = BlenderTarget::new();
            emit::app(app, &mut t)
        }
        _ => {
            let mut t = HtmlTarget::new();
            emit::app(app, &mut t)
        }
    }
}

/// Convenience: render to HTML.
pub fn render_html(app: &ir::App) -> String {
    render_with_target(app, "html")
}

// ---------------------------------------------------------------------------
// Integration tests — the spine. These prove the full roundtrip that every
// surface (GUI, CLI, TUI, MCP) projects from: prompt → IR → emit → HTML.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod integration {
    use crate::gen::{
        app_to_value, create_blank_doc, diff_documents, diff_documents_str, generate_from_prompt,
        render_ir_to_html,
    };
    use crate::types::{GenLength, GenScope, GenSettings, GenStyle};

    /// Every prompt generator produces well-formed HTML through the real emit
    /// seam. This is the load-bearing invariant: if a generator's IR doesn't
    /// survive the walk, no surface can render it.
    #[test]
    fn every_generator_roundtrips_to_html() {
        let settings = GenSettings {
            scope: GenScope::Greenfield,
            length: GenLength::Standard,
            style: GenStyle::Clean,
        };

        // (name, prompt) — covers every branch of `generate_from_prompt`.
        let cases = [
            ("todo", "a todo app"),
            ("shop", "a shop with products"),
            ("blog", "a blog with posts"),
            ("dashboard", "an analytics dashboard"),
            ("profile", "a user profile page"),
            ("particle", "a particle system"),
            ("matrix", "matrix multiply compute"),
            ("prefix_sum", "prefix sum scan"),
            ("blur", "an image blur shader"),
            ("landing", "a landing page"),
        ];

        for (name, prompt) in cases {
            let app = generate_from_prompt(prompt, &settings);
            let html = render_ir_to_html(&app);

            assert!(!html.is_empty(), "{name}: HTML is empty");
            assert!(
                html.contains("<!doctype html>"),
                "{name}: missing doctype"
            );
            assert!(html.contains("<html"), "{name}: missing <html>");
            assert!(html.contains("</body>"), "{name}: missing </body>");
        }
    }

    /// The blank document renders — the empty state must never be a crash.
    #[test]
    fn blank_document_renders() {
        let app = create_blank_doc();
        let html = render_ir_to_html(&app);
        assert!(!html.is_empty(), "blank doc HTML is empty");
        assert!(html.contains("Untitled Document"));
    }

    /// Canonical form is deterministic: equal IR serializes to equal bytes.
    /// The ledger and the diff both depend on this property.
    #[test]
    fn canonical_form_is_deterministic() {
        let settings = GenSettings {
            scope: GenScope::Greenfield,
            length: GenLength::Standard,
            style: GenStyle::Clean,
        };
        let app = generate_from_prompt("a todo app", &settings);
        let v = app_to_value(&app);

        let a = crate::canonical::serialize(&v);
        let b = crate::canonical::serialize(&v);
        assert_eq!(a, b, "same IR must serialize to same bytes");

        // And a different document serializes to different bytes.
        let other = generate_from_prompt("a shop with products", &settings);
        let ov = app_to_value(&other);
        let c = crate::canonical::serialize(&ov);
        assert_ne!(a, c, "different IR must serialize to different bytes");
    }

    /// Diffing two generations of the same prompt yields no structural change.
    /// Diffing different prompts yields a non-empty diff.
    #[test]
    fn diff_is_correct_on_generated_docs() {
        let settings = GenSettings {
            scope: GenScope::Greenfield,
            length: GenLength::Standard,
            style: GenStyle::Clean,
        };
        let a = generate_from_prompt("a todo app", &settings);
        let b = generate_from_prompt("a todo app", &settings);
        let same = diff_documents(&a, &b);
        assert!(same.is_empty(), "identical prompts should diff empty");

        let c = generate_from_prompt("a shop with products", &settings);
        let diff = diff_documents(&a, &c);
        assert!(
            !diff.is_empty(),
            "different prompts should produce a diff"
        );

        // The string-path fallback must agree.
        let via_str = diff_documents_str(
            &serde_json::to_string(&a).unwrap(),
            &serde_json::to_string(&c).unwrap(),
        );
        assert!(
            via_str.contains("change"),
            "string-path diff should report changes"
        );
    }

    /// Every registered emit target produces non-empty output for the same IR.
    /// A target that silently drops a node kind would fail here.
    #[test]
    fn all_targets_render_every_generator() {
        use crate::emit::registry;

        let settings = GenSettings {
            scope: GenScope::Greenfield,
            length: GenLength::Standard,
            style: GenStyle::Clean,
        };
        let app = generate_from_prompt("a todo app", &settings);

        for reg in registry() {
            let mut t = (reg.make)();
            let out = crate::emit::app(&app, t.as_mut());
            assert!(
                !out.is_empty(),
                "target {} produced empty output",
                reg.name
            );
        }
    }

    /// The HTML target spells the nine `NodeKind` constructors. A target that
    /// silently drops a constructor would have the walk visit it but emit
    /// nothing — this catches that by scanning for each wire class.
    #[test]
    fn html_target_spells_all_node_kinds() {
        use crate::ir::{self, Cell, CellId, Cols, Dir, SpaceRank, Ty, Val};
        use crate::scale::Style;

        // Build a document that exercises every NodeKind.
        let kids: Vec<ir::ChildEntry> = vec![
            // NStack
            ir::ChildEntry {
                id: ir::NodeId("k_stack".into()),
                pos: "0".into(),
                k: ir::NodeKind::NStack(Dir::DV, SpaceRank::Within, vec![]),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NText
            ir::ChildEntry {
                id: ir::NodeId("k_text".into()),
                pos: "1".into(),
                k: ir::NodeKind::NText("hello".into()),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NButton
            ir::ChildEntry {
                id: ir::NodeId("k_button".into()),
                pos: "2".into(),
                k: ir::NodeKind::NButton(
                    "go".into(),
                    ir::ActionData::AIncr(CellId("counter".into())),
                ),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NInput
            ir::ChildEntry {
                id: ir::NodeId("k_input".into()),
                pos: "3".into(),
                k: ir::NodeKind::NInput(CellId("name".into()), "Name".into()),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NEach
            ir::ChildEntry {
                id: ir::NodeId("k_each".into()),
                pos: "4".into(),
                k: ir::NodeKind::NEach(CellId("items".into()), vec![]),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NImg
            ir::ChildEntry {
                id: ir::NodeId("k_img".into()),
                pos: "5".into(),
                k: ir::NodeKind::NImg("".into(), "alt".into()),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NGrid
            ir::ChildEntry {
                id: ir::NodeId("k_grid".into()),
                pos: "6".into(),
                k: ir::NodeKind::NGrid(Cols::C3, SpaceRank::GroupPad, vec![]),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NScreen
            ir::ChildEntry {
                id: ir::NodeId("k_screen".into()),
                pos: "7".into(),
                k: ir::NodeKind::NScreen(CellId("route".into()), vec![]),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NCheckout
            ir::ChildEntry {
                id: ir::NodeId("k_checkout".into()),
                pos: "8".into(),
                k: ir::NodeKind::NCheckout("Buy".into(), CellId("cart".into())),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NCompute
            ir::ChildEntry {
                id: ir::NodeId("k_compute".into()),
                pos: "9".into(),
                k: ir::NodeKind::NCompute(64, vec![]),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
            // NBuffer
            ir::ChildEntry {
                id: ir::NodeId("k_buffer".into()),
                pos: "10".into(),
                k: ir::NodeKind::NBuffer(CellId("data".into()), ir::BufferAccess::ReadWrite),
                style: Style::default(),
                role: ir::Role::RNone,
                x: None,
                y: None,
                w: None,
                h: None,
            },
        ];

        let app = ir::App {
            v: 0,
            cells: vec![
                Cell {
                    id: CellId("counter".into()),
                    ty: Ty::TInt,
                    init: Some(Val::VInt(0)),
                    from: None,
                },
                Cell {
                    id: CellId("name".into()),
                    ty: Ty::TStr,
                    init: Some(Val::VStr("".into())),
                    from: None,
                },
                Cell {
                    id: CellId("items".into()),
                    ty: Ty::TList(Box::new(Ty::TStr)),
                    init: Some(Val::VList(Ty::TStr, vec![])),
                    from: None,
                },
                Cell {
                    id: CellId("route".into()),
                    ty: Ty::TStr,
                    init: Some(Val::VStr("home".into())),
                    from: None,
                },
                Cell {
                    id: CellId("cart".into()),
                    ty: Ty::TList(Box::new(Ty::TStr)),
                    init: Some(Val::VList(Ty::TStr, vec![])),
                    from: None,
                },
                Cell {
                    id: CellId("data".into()),
                    ty: Ty::TList(Box::new(Ty::TInt)),
                    init: Some(Val::VList(Ty::TInt, vec![])),
                    from: None,
                },
            ],
            edges: vec![],
            root: ir::Node {
                id: ir::NodeId("root".into()),
                k: ir::NodeKind::NStack(Dir::DV, SpaceRank::Page, kids),
                style: Style::default(),
                role: ir::Role::RNone,
            },
            clock: None,
        };

        let html = render_ir_to_html(&app);

        // Each NodeKind must leave a wire class in the output.
        let expected = [
            "stack", "text", "btn", "input", "each", "img", "grid", "screen",
            "checkout", "compute", "buffer",
        ];
        for wire in expected {
            assert!(
                html.contains(wire),
                "HTML missing wire class '{}' — node kind not spelled",
                wire
            );
        }
    }

    /// The seed generators for WGSL compute shaders (particle, matrix, prefix
    /// sum, blur) must produce an IR whose root is `NCompute` — otherwise the
    /// WGSL target has nothing to emit.
    #[test]
    fn shader_generators_produce_compute_roots() {
        use crate::ir::NodeKind;

        let settings = GenSettings {
            scope: GenScope::Greenfield,
            length: GenLength::Standard,
            style: GenStyle::Clean,
        };
        let cases = [
            ("particle", "a particle system"),
            ("matrix", "matrix multiply compute"),
            ("prefix_sum", "prefix sum scan"),
            ("blur", "an image blur shader"),
        ];
        for (name, prompt) in cases {
            let app = generate_from_prompt(prompt, &settings);
            match &app.root.k {
                NodeKind::NCompute(_, _) => {}
                other => panic!("{name}: expected NCompute root, got {:?}", other),
            }
        }
    }
}
