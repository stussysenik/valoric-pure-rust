//! Generation — produce IR from prompts.

use crate::ir::*;
use crate::scale::Style;
use std::collections::HashMap;

/// Generate a document from a natural-language prompt.
pub fn generate_from_prompt(prompt: &str, settings: &crate::types::GenSettings) -> App {
    let prompt_lower = prompt.to_lowercase();
    
    // Order matters: more specific matches must come before substring matches.
    // "particle" contains "article", "prefix sum" contains "fix", etc.
    if prompt_lower.contains("todo") || prompt_lower.contains("task") {
        generate_todo_app(settings)
    } else if prompt_lower.contains("shop") || prompt_lower.contains("store") || prompt_lower.contains("product") {
        generate_shop_app(settings)
    } else if prompt_lower.contains("particle") || prompt_lower.contains("particles") {
        generate_particle_system(settings)
    } else if prompt_lower.contains("matrix") || prompt_lower.contains("matmul") || prompt_lower.contains("multiply matrices") {
        generate_matrix_multiply(settings)
    } else if prompt_lower.contains("prefix sum") || prompt_lower.contains("scan") || prompt_lower.contains("prefix") {
        generate_prefix_sum(settings)
    } else if prompt_lower.contains("blur") || prompt_lower.contains("image filter") || prompt_lower.contains("convolution") || prompt_lower.contains("shader") {
        generate_image_filter(settings)
    } else if prompt_lower.contains("dashboard") || prompt_lower.contains("analytics") || prompt_lower.contains("stats") {
        generate_dashboard_app(settings)
    } else if prompt_lower.contains("profile") || prompt_lower.contains("user") || prompt_lower.contains("account") {
        generate_profile_app(settings)
    } else if prompt_lower.contains("blog") || prompt_lower.contains("article") || prompt_lower.contains("post") {
        generate_blog_app(settings)
    } else {
        generate_landing_page(prompt, settings)
    }
}

/// Create a blank document.
pub fn create_blank_doc() -> App {
    App {
        v: 0,
        cells: vec![],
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
                        k: NodeKind::NText("Untitled Document".into()),
                        style: Style {
                            step: Some(crate::scale::TypeStep::Ts5),
                            ..Default::default()
                        },
                        role: Role::RHead,
                        x: None, y: None, w: None, h: None,
                    },
                    ChildEntry {
                        id: NodeId("subtitle".into()),
                        pos: "1".into(),
                        k: NodeKind::NText("Start by describing what you want to build…".into()),
                        style: Style {
                            step: Some(crate::scale::TypeStep::Ts1),
                            fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                            ..Default::default()
                        },
                        role: Role::RBody,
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

/// Render an IR document to an HTML string.
///
/// Delegates to the shared [`valoric::emit::app`] walk through the `HtmlTarget`
/// — the same seam the headless shell uses. One walk, one source of truth: the
/// GUI and the CLI render byte-identically because both are projections of the
/// IR, never independent templates.
pub fn render_ir_to_html(app: &App) -> String {
    let mut target = crate::emit::html::HtmlTarget::new();
    crate::emit::app(app, &mut target)
}

// --- Document generators ---

fn generate_todo_app(settings: &crate::types::GenSettings) -> App {
    let _length = match settings.length {
        crate::types::GenLength::Minimal => 3,
        crate::types::GenLength::Standard => 5,
        crate::types::GenLength::Detailed => 8,
        crate::types::GenLength::Comprehensive => 12,
    };

    let rec_ty = Ty::TRec(vec![
        Field { name: "key".into(), ty: Ty::TStr },
        Field { name: "text".into(), ty: Ty::TStr },
        Field { name: "done".into(), ty: Ty::TBool },
    ]);

    let todos = vec![
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr("1".into())),
            ("text".into(), Val::VStr("Review design system".into())),
            ("done".into(), Val::VBool(false)),
        ])),
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr("2".into())),
            ("text".into(), Val::VStr("Ship v0 to the world".into())),
            ("done".into(), Val::VBool(false)),
        ])),
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr("3".into())),
            ("text".into(), Val::VStr("Celebrate launch".into())),
            ("done".into(), Val::VBool(true)),
        ])),
    ];

    let cells = vec![
        Cell {
            id: CellId("todos".into()),
            ty: Ty::TList(Box::new(rec_ty.clone())),
            init: Some(Val::VList(rec_ty.clone(), todos)),
            from: None,
        },
        Cell {
            id: CellId("new_task".into()),
            ty: Ty::TStr,
            init: Some(Val::VStr(String::new())),
            from: None,
        },
        Cell {
            id: CellId("counter".into()),
            ty: Ty::TInt,
            init: Some(Val::VInt(3)),
            from: None,
        },
    ];

    App {
        v: 0,
        cells,
        edges: vec![],
        root: Node {
            id: NodeId("root".into()),
            k: NodeKind::NStack(Dir::DV, SpaceRank::Page, vec![
                ChildEntry {
                    id: NodeId("header".into()),
                    pos: "0".into(),
                    k: NodeKind::NStack(Dir::DH, SpaceRank::Between, vec![
                        ChildEntry {
                            id: NodeId("title".into()),
                            pos: "0".into(),
                            k: NodeKind::NText("Tasks".into()),
                            style: Style {
                                step: Some(crate::scale::TypeStep::Ts6),
                                weight: Some(crate::scale::Weight::WtBold),
                                ..Default::default()
                            },
                            role: Role::RHead,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("count".into()),
                            pos: "1".into(),
                            k: NodeKind::NText("3 items".into()),
                            style: Style {
                                step: Some(crate::scale::TypeStep::Ts1),
                                fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                                ..Default::default()
                            },
                            role: Role::RVal,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId("input_row".into()),
                    pos: "1".into(),
                    k: NodeKind::NStack(Dir::DH, SpaceRank::Within, vec![
                        ChildEntry {
                            id: NodeId("input".into()),
                            pos: "0".into(),
                            k: NodeKind::NInput(CellId("new_task".into()), "Add a task…".into()),
                            style: Default::default(),
                            role: Role::RNone,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("add_btn".into()),
                            pos: "1".into(),
                            k: NodeKind::NButton("Add".into(), ActionData::AIncr(CellId("counter".into()))),
                            style: Default::default(),
                            role: Role::RNone,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId("list".into()),
                    pos: "2".into(),
                    k: NodeKind::NEach(CellId("todos".into()), vec![
                        ChildEntry {
                            id: NodeId("item".into()),
                            pos: "0".into(),
                            k: NodeKind::NStack(Dir::DH, SpaceRank::Within, vec![
                                ChildEntry {
                                    id: NodeId("check".into()),
                                    pos: "0".into(),
                                    k: NodeKind::NButton("☐".into(), ActionData::AToggle(Path {
                                        root: CellId("todos".into()),
                                        steps: vec![Step::PRow, Step::PField("done".into())],
                                    })),
                                    style: Default::default(),
                                    role: Role::RNone,
                                    x: None, y: None, w: None, h: None,
                                },
                                ChildEntry {
                                    id: NodeId("text".into()),
                                    pos: "1".into(),
                                    k: NodeKind::NText("Task text".into()),
                                    style: Default::default(),
                                    role: Role::RBody,
                                    x: None, y: None, w: None, h: None,
                                },
                            ]),
                            style: Default::default(),
                            role: Role::RItem,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

fn generate_shop_app(_settings: &crate::types::GenSettings) -> App {
    let rec_ty = Ty::TRec(vec![
        Field { name: "key".into(), ty: Ty::TStr },
        Field { name: "name".into(), ty: Ty::TStr },
        Field { name: "price".into(), ty: Ty::TInt },
    ]);

    let products = vec![
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr("1".into())),
            ("name".into(), Val::VStr("Valoric Tee".into())),
            ("price".into(), Val::VInt(32)),
        ])),
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr("2".into())),
            ("name".into(), Val::VStr("Kernel Hoodie".into())),
            ("price".into(), Val::VInt(64)),
        ])),
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr("3".into())),
            ("name".into(), Val::VStr("IR Sticker Pack".into())),
            ("price".into(), Val::VInt(8)),
        ])),
    ];

    App {
        v: 0,
        cells: vec![
            Cell {
                id: CellId("products".into()),
                ty: Ty::TList(Box::new(rec_ty.clone())),
                init: Some(Val::VList(rec_ty.clone(), products)),
                from: None,
            },
        ],
        edges: vec![],
        root: Node {
            id: NodeId("root".into()),
            k: NodeKind::NStack(Dir::DV, SpaceRank::Page, vec![
                ChildEntry {
                    id: NodeId("header".into()),
                    pos: "0".into(),
                    k: NodeKind::NText("Shop".into()),
                    style: Style {
                        step: Some(crate::scale::TypeStep::Ts6),
                        weight: Some(crate::scale::Weight::WtBold),
                        ..Default::default()
                    },
                    role: Role::RHead,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId("grid".into()),
                    pos: "1".into(),
                    k: NodeKind::NGrid(Cols::C3, SpaceRank::GroupPad, vec![
                        ChildEntry {
                            id: NodeId("p1".into()),
                            pos: "0".into(),
                            k: NodeKind::NStack(Dir::DV, SpaceRank::Within, vec![
                                ChildEntry {
                                    id: NodeId("p1_img".into()),
                                    pos: "0".into(),
                                    k: NodeKind::NImg("".into(), "Valoric Tee".into()),
                                    style: Style {
                                        bg: Some(crate::scale::Paint::PPaper(crate::scale::PaperTone::Pa10)),
                                        radius: Some(crate::scale::Radius::RaM),
                                        ..Default::default()
                                    },
                                    role: Role::RMedia,
                                    x: None, y: None, w: None, h: None,
                                },
                                ChildEntry {
                                    id: NodeId("p1_name".into()),
                                    pos: "1".into(),
                                    k: NodeKind::NText("Valoric Tee".into()),
                                    style: Default::default(),
                                    role: Role::RBody,
                                    x: None, y: None, w: None, h: None,
                                },
                                ChildEntry {
                                    id: NodeId("p1_price".into()),
                                    pos: "2".into(),
                                    k: NodeKind::NText("$32".into()),
                                    style: Style {
                                        weight: Some(crate::scale::Weight::WtMed),
                                        ..Default::default()
                                    },
                                    role: Role::RVal,
                                    x: None, y: None, w: None, h: None,
                                },
                            ]),
                            style: Default::default(),
                            role: Role::RItem,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

fn generate_blog_app(settings: &crate::types::GenSettings) -> App {
    let post_count = match settings.length {
        crate::types::GenLength::Minimal => 2,
        crate::types::GenLength::Standard => 3,
        crate::types::GenLength::Detailed => 4,
        crate::types::GenLength::Comprehensive => 6,
    };

    let posts = vec![
        ("1", "Why typed IR matters for generative UI", "Design systems crash when markup is hand-rolled strings. A typed intermediate representation makes every emit a pure function of data — so the same document renders identically in a browser, a shell, or a queue.", "Mar 12"),
        ("2", "The emit seam: one walk, many targets", "An IR node knows nothing about HTML. A Target impl knows nothing about prompts. The compiler marries them in a single exhaustive walk — add a node kind and every target breaks at compile time until it handles it.", "Mar 9"),
        ("3", "Deterministic diffs over canonical form", "Two documents are equal iff their canonical bytes are equal. That property makes the version ledger trustworthy: a diff is a function of the data, never of key order or whitespace.", "Mar 4"),
        ("4", "Ledger, not lossy history", "Re-generating a document updates its latest snapshot instead of piling up duplicates. The append-only ledger stays idempotent per id, so the History panel always compares meaningful states.", "Feb 27"),
        ("5", "From prompt to portable interface", "A natural-language prompt becomes a typed IR tree, which becomes token-driven HTML. The pipeline is deterministic end to end — CI, batch generation, and the GUI all share one kernel.", "Feb 20"),
        ("6", "Design tokens as data", "No inline pixels in emitted output. Every color, space, and type step is a var() reference into a single token algebra — so a skin swap is a data change, not a find-and-replace.", "Feb 14"),
    ];

    let rec_ty = Ty::TRec(vec![
        Field { name: "key".into(), ty: Ty::TStr },
        Field { name: "title".into(), ty: Ty::TStr },
        Field { name: "body".into(), ty: Ty::TStr },
        Field { name: "date".into(), ty: Ty::TStr },
    ]);

    let cell_vals: Vec<Val> = posts[..post_count].iter().map(|(k, t, b, d)| {
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr((*k).into())),
            ("title".into(), Val::VStr((*t).into())),
            ("body".into(), Val::VStr((*b).into())),
            ("date".into(), Val::VStr((*d).into())),
        ]))
    }).collect();

    App {
        v: 0,
        cells: vec![
            Cell {
                id: CellId("posts".into()),
                ty: Ty::TList(Box::new(rec_ty.clone())),
                init: Some(Val::VList(rec_ty, cell_vals)),
                from: None,
            },
            Cell {
                id: CellId("read_count".into()),
                ty: Ty::TInt,
                init: Some(Val::VInt(0)),
                from: None,
            },
        ],
        edges: vec![],
        root: Node {
            id: NodeId("root".into()),
            k: NodeKind::NStack(Dir::DV, SpaceRank::Page, vec![
                ChildEntry {
                    id: NodeId("masthead".into()),
                    pos: "0".into(),
                    k: NodeKind::NStack(Dir::DH, SpaceRank::Between, vec![
                        ChildEntry {
                            id: NodeId("title".into()),
                            pos: "0".into(),
                            k: NodeKind::NText("Field Notes".into()),
                            style: Style {
                                step: Some(crate::scale::TypeStep::Ts7),
                                weight: Some(crate::scale::Weight::WtBold),
                                ..Default::default()
                            },
                            role: Role::RHead,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("count".into()),
                            pos: "1".into(),
                            k: NodeKind::NText(format!("{post_count} posts").into()),
                            style: Style {
                                step: Some(crate::scale::TypeStep::Ts1),
                                fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                                ..Default::default()
                            },
                            role: Role::RVal,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId("list".into()),
                    pos: "1".into(),
                    k: NodeKind::NEach(CellId("posts".into()), vec![
                        ChildEntry {
                            id: NodeId("post".into()),
                            pos: "0".into(),
                            k: NodeKind::NStack(Dir::DV, SpaceRank::Within, vec![
                                ChildEntry {
                                    id: NodeId("post_date".into()),
                                    pos: "0".into(),
                                    k: NodeKind::NText("Feb 14".into()),
                                    style: Style {
                                        step: Some(crate::scale::TypeStep::Ts0),
                                        fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                                        ..Default::default()
                                    },
                                    role: Role::RNote,
                                    x: None, y: None, w: None, h: None,
                                },
                                ChildEntry {
                                    id: NodeId("post_title".into()),
                                    pos: "1".into(),
                                    k: NodeKind::NText("Post title".into()),
                                    style: Style {
                                        step: Some(crate::scale::TypeStep::Ts4),
                                        weight: Some(crate::scale::Weight::WtBold),
                                        ..Default::default()
                                    },
                                    role: Role::RBody,
                                    x: None, y: None, w: None, h: None,
                                },
                                ChildEntry {
                                    id: NodeId("post_body".into()),
                                    pos: "2".into(),
                                    k: NodeKind::NText("Post body…".into()),
                                    style: Style {
                                        measure: Some(crate::scale::Measure::MeText),
                                        fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammarSoft)),
                                        ..Default::default()
                                    },
                                    role: Role::RBody,
                                    x: None, y: None, w: None, h: None,
                                },
                            ]),
                            style: Default::default(),
                            role: Role::RItem,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

fn generate_dashboard_app(settings: &crate::types::GenSettings) -> App {
    let series = match settings.length {
        crate::types::GenLength::Minimal => 4,
        crate::types::GenLength::Standard => 6,
        crate::types::GenLength::Detailed => 8,
        crate::types::GenLength::Comprehensive => 12,
    };
    let rec_ty = Ty::TRec(vec![
        Field { name: "key".into(), ty: Ty::TStr },
        Field { name: "label".into(), ty: Ty::TStr },
        Field { name: "value".into(), ty: Ty::TStr },
        Field { name: "delta".into(), ty: Ty::TStr },
    ]);
    let stats = vec![
        ("1", "Active users", "1,234", "+12%"),
        ("2", "Documents", "847", "+5%"),
        ("3", "Emit targets", "4", "+1"),
        ("4", "Uptime", "99.98%", "—"),
        ("5", "Prompts today", "218", "+34%"),
        ("6", "Avg cells/doc", "6.2", "+0.4"),
        ("7", "Diffs computed", "1,021", "+18%"),
        ("8", "Ledger versions", "312", "+9%"),
        ("9", "Render ms", "14", "−3"),
        ("10", "Error rate", "0.1%", "−0.02"),
        ("11", "Skins shipped", "4", "—"),
        ("12", "Queue depth", "0", "—"),
    ];
    let cell_vals: Vec<Val> = stats[..stats.len().min(usize::max(4, series))].iter().map(|(k, l, v, d)| {
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr((*k).into())),
            ("label".into(), Val::VStr((*l).into())),
            ("value".into(), Val::VStr((*v).into())),
            ("delta".into(), Val::VStr((*d).into())),
        ]))
    }).collect();

    let stat_cards: Vec<ChildEntry> = (0..usize::max(4, series)).map(|i| {
        let pos = format!("{i}");
        ChildEntry {
            id: NodeId(format!("s{i}")),
            pos: pos.clone().into(),
            k: NodeKind::NStack(Dir::DV, SpaceRank::Within, vec![
                ChildEntry {
                    id: NodeId(format!("s{i}_v")),
                    pos: "0".into(),
                    k: NodeKind::NText("—".into()),
                    style: Style {
                        step: Some(crate::scale::TypeStep::Ts5),
                        weight: Some(crate::scale::Weight::WtBold),
                        ..Default::default()
                    },
                    role: Role::RVal,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId(format!("s{i}_l")),
                    pos: "1".into(),
                    k: NodeKind::NText("—".into()),
                    style: Style {
                        fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                        ..Default::default()
                    },
                    role: Role::RBody,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId(format!("s{i}_d")),
                    pos: "2".into(),
                    k: NodeKind::NText("—".into()),
                    style: Style {
                        step: Some(crate::scale::TypeStep::Ts0),
                        fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammarSoft)),
                        ..Default::default()
                    },
                    role: Role::RNote,
                    x: None, y: None, w: None, h: None,
                },
            ]),
            style: Default::default(),
            role: Role::RItem,
            x: None, y: None, w: None, h: None,
        }
    }).collect();

    App {
        v: 0,
        cells: vec![
            Cell {
                id: CellId("stats".into()),
                ty: Ty::TList(Box::new(rec_ty.clone())),
                init: Some(Val::VList(rec_ty, cell_vals)),
                from: None,
            },
            Cell {
                id: CellId("series".into()),
                ty: Ty::TInt,
                init: Some(Val::VInt(series as i64)),
                from: None,
            },
        ],
        edges: vec![],
        root: Node {
            id: NodeId("root".into()),
            k: NodeKind::NStack(Dir::DV, SpaceRank::Page, vec![
                ChildEntry {
                    id: NodeId("title".into()),
                    pos: "0".into(),
                    k: NodeKind::NText("Dashboard".into()),
                    style: Style {
                        step: Some(crate::scale::TypeStep::Ts6),
                        weight: Some(crate::scale::Weight::WtBold),
                        ..Default::default()
                    },
                    role: Role::RHead,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId("stats".into()),
                    pos: "1".into(),
                    k: NodeKind::NEach(CellId("stats".into()), stat_cards),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

fn generate_profile_app(_settings: &crate::types::GenSettings) -> App {
    let rec_ty = Ty::TRec(vec![
        Field { name: "key".into(), ty: Ty::TStr },
        Field { name: "action".into(), ty: Ty::TStr },
        Field { name: "when".into(), ty: Ty::TStr },
    ]);
    let activity = vec![
        ("1", "Generated a todo app", "2m ago"),
        ("2", "Compared two versions", "1h ago"),
        ("3", "Exported IR to JSON", "3h ago"),
        ("4", "Switched skin to editorial", "yesterday"),
        ("5", "Created a blank document", "2d ago"),
    ];
    let cell_vals: Vec<Val> = activity.iter().map(|(k, a, w)| {
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr((*k).into())),
            ("action".into(), Val::VStr((*a).into())),
            ("when".into(), Val::VStr((*w).into())),
        ]))
    }).collect();

    App {
        v: 0,
        cells: vec![
            Cell {
                id: CellId("activity".into()),
                ty: Ty::TList(Box::new(rec_ty.clone())),
                init: Some(Val::VList(rec_ty, cell_vals)),
                from: None,
            },
            Cell {
                id: CellId("followers".into()),
                ty: Ty::TInt,
                init: Some(Val::VInt(48)),
                from: None,
            },
        ],
        edges: vec![],
        root: Node {
            id: NodeId("root".into()),
            k: NodeKind::NStack(Dir::DV, SpaceRank::Page, vec![
                ChildEntry {
                    id: NodeId("card".into()),
                    pos: "0".into(),
                    k: NodeKind::NStack(Dir::DV, SpaceRank::Within, vec![
                        ChildEntry {
                            id: NodeId("avatar".into()),
                            pos: "0".into(),
                            k: NodeKind::NImg("".into(), "avatar".into()),
                            style: Style {
                                bg: Some(crate::scale::Paint::PPaper(crate::scale::PaperTone::Pa10)),
                                radius: Some(crate::scale::Radius::RaFull),
                                ..Default::default()
                            },
                            role: Role::RMedia,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("name".into()),
                            pos: "1".into(),
                            k: NodeKind::NText("Alex Rivera".into()),
                            style: Style {
                                step: Some(crate::scale::TypeStep::Ts6),
                                weight: Some(crate::scale::Weight::WtBold),
                                ..Default::default()
                            },
                            role: Role::RHead,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("bio".into()),
                            pos: "2".into(),
                            k: NodeKind::NText("Builds typed interface systems. Believes markup should be a pure function of data.".into()),
                            style: Style {
                                measure: Some(crate::scale::Measure::MeText),
                                fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                                ..Default::default()
                            },
                            role: Role::RBody,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("followers".into()),
                            pos: "3".into(),
                            k: NodeKind::NText("48 followers".into()),
                            style: Style {
                                step: Some(crate::scale::TypeStep::Ts1),
                                fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammarSoft)),
                                ..Default::default()
                            },
                            role: Role::RVal,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RItem,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId("activity".into()),
                    pos: "1".into(),
                    k: NodeKind::NEach(CellId("activity".into()), vec![
                        ChildEntry {
                            id: NodeId("row".into()),
                            pos: "0".into(),
                            k: NodeKind::NStack(Dir::DH, SpaceRank::Between, vec![
                                ChildEntry {
                                    id: NodeId("row_action".into()),
                                    pos: "0".into(),
                                    k: NodeKind::NText("Action".into()),
                                    style: Default::default(),
                                    role: Role::RBody,
                                    x: None, y: None, w: None, h: None,
                                },
                                ChildEntry {
                                    id: NodeId("row_when".into()),
                                    pos: "1".into(),
                                    k: NodeKind::NText("When".into()),
                                    style: Style {
                                        step: Some(crate::scale::TypeStep::Ts0),
                                        fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammarSoft)),
                                        ..Default::default()
                                    },
                                    role: Role::RNote,
                                    x: None, y: None, w: None, h: None,
                                },
                            ]),
                            style: Default::default(),
                            role: Role::RItem,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

fn generate_landing_page(prompt: &str, _settings: &crate::types::GenSettings) -> App {
    let features = vec![
        ("1", "Typed IR", "Every document is a typed tree. Add a node kind and every emit target breaks at compile time until it handles it — the type system is the spec."),
        ("2", "One walk", "The compiler walks the IR once and hands each node to a Target. The GUI and the shell render byte-identically because both are projections of the same tree."),
        ("3", "Deterministic diff", "Documents compare by canonical bytes. The version ledger is trustworthy because a diff is a function of the data, never of formatting."),
        ("4", "Token-driven HTML", "Emitted markup references only design tokens — no inline pixels. A skin swap is a data change, not a find-and-replace across templates."),
        ("5", "Headless shell", "The same kernel drives a scriptable CLI. CI, batch generation, and reproducible builds all run without a browser."),
        ("6", "Append-only ledger", "Every generation snapshots IR into an idempotent ledger. Re-generating updates the latest version instead of piling up duplicates."),
    ];
    let rec_ty = Ty::TRec(vec![
        Field { name: "key".into(), ty: Ty::TStr },
        Field { name: "title".into(), ty: Ty::TStr },
        Field { name: "body".into(), ty: Ty::TStr },
    ]);
    let cell_vals: Vec<Val> = features.iter().map(|(k, t, b)| {
        Val::VRec(HashMap::from([
            ("key".into(), Val::VStr((*k).into())),
            ("title".into(), Val::VStr((*t).into())),
            ("body".into(), Val::VStr((*b).into())),
        ]))
    }).collect();

    App {
        v: 0,
        cells: vec![
            Cell {
                id: CellId("features".into()),
                ty: Ty::TList(Box::new(rec_ty.clone())),
                init: Some(Val::VList(rec_ty, cell_vals)),
                from: None,
            },
            Cell {
                id: CellId("signups".into()),
                ty: Ty::TInt,
                init: Some(Val::VInt(0)),
                from: None,
            },
        ],
        edges: vec![],
        root: Node {
            id: NodeId("root".into()),
            k: NodeKind::NStack(Dir::DV, SpaceRank::Page, vec![
                ChildEntry {
                    id: NodeId("hero".into()),
                    pos: "0".into(),
                    k: NodeKind::NStack(Dir::DV, SpaceRank::Sections, vec![
                        ChildEntry {
                            id: NodeId("title".into()),
                            pos: "0".into(),
                            k: NodeKind::NText(prompt.chars().take(60).collect::<String>()),
                            style: Style {
                                step: Some(crate::scale::TypeStep::Ts7),
                                weight: Some(crate::scale::Weight::WtBold),
                                ..Default::default()
                            },
                            role: Role::RHead,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("subtitle".into()),
                            pos: "1".into(),
                            k: NodeKind::NText("Turn conversation into portable interface systems — a typed document compiler with a deterministic pipeline.".into()),
                            style: Style {
                                step: Some(crate::scale::TypeStep::Ts2),
                                fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                                ..Default::default()
                            },
                            role: Role::RBody,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("cta_row".into()),
                            pos: "2".into(),
                            k: NodeKind::NStack(Dir::DH, SpaceRank::Within, vec![
                                ChildEntry {
                                    id: NodeId("cta".into()),
                                    pos: "0".into(),
                                    k: NodeKind::NButton("Get Started".into(), ActionData::AIncr(CellId("signups".into()))),
                                    style: Default::default(),
                                    role: Role::RNone,
                                    x: None, y: None, w: None, h: None,
                                },
                                ChildEntry {
                                    id: NodeId("cta_count".into()),
                                    pos: "1".into(),
                                    k: NodeKind::NText("0 signups".into()),
                                    style: Style {
                                        fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                                        ..Default::default()
                                    },
                                    role: Role::RVal,
                                    x: None, y: None, w: None, h: None,
                                },
                            ]),
                            style: Default::default(),
                            role: Role::RNone,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId("features".into()),
                    pos: "1".into(),
                    k: NodeKind::NEach(CellId("features".into()), vec![
                        ChildEntry {
                            id: NodeId("feat".into()),
                            pos: "0".into(),
                            k: NodeKind::NStack(Dir::DV, SpaceRank::Within, vec![
                                ChildEntry {
                                    id: NodeId("feat_title".into()),
                                    pos: "0".into(),
                                    k: NodeKind::NText("Feature".into()),
                                    style: Style {
                                        step: Some(crate::scale::TypeStep::Ts3),
                                        weight: Some(crate::scale::Weight::WtBold),
                                        ..Default::default()
                                    },
                                    role: Role::RHead,
                                    x: None, y: None, w: None, h: None,
                                },
                                ChildEntry {
                                    id: NodeId("feat_body".into()),
                                    pos: "1".into(),
                                    k: NodeKind::NText("Description".into()),
                                    style: Style {
                                        measure: Some(crate::scale::Measure::MeText),
                                        fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                                        ..Default::default()
                                    },
                                    role: Role::RBody,
                                    x: None, y: None, w: None, h: None,
                                },
                            ]),
                            style: Default::default(),
                            role: Role::RItem,
                            x: None, y: None, w: None, h: None,
                        },
                    ]),
                    style: Default::default(),
                    role: Role::RNone,
                    x: None, y: None, w: None, h: None,
                },
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Shorthand for a leaf `ChildEntry` with default style/role.
fn leaf_at(id: &str, pos: &str, k: NodeKind) -> ChildEntry {
    ChildEntry {
        id: NodeId(id.into()),
        pos: pos.into(),
        k,
        style: Default::default(),
        role: Role::RNone,
        x: None,
        y: None,
        w: None,
        h: None,
    }
}

/// Shorthand for a child entry with a nested node.
fn child(id: &str, pos: &str, k: NodeKind) -> ChildEntry {
    ChildEntry {
        id: NodeId(id.into()),
        pos: pos.into(),
        k,
        style: Default::default(),
        role: Role::RNone,
        x: None,
        y: None,
        w: None,
        h: None,
    }
}

// ---------------------------------------------------------------------------
// Shader generators — NCompute root, NBuffer bindings, NEach body
// ---------------------------------------------------------------------------

/// Particle system: integrate position from velocity in a compute shader.
fn generate_particle_system(_settings: &crate::types::GenSettings) -> App {
    let vec3rec = Ty::TRec(vec![
        Field { name: "x".into(), ty: Ty::TInt },
        Field { name: "y".into(), ty: Ty::TInt },
        Field { name: "z".into(), ty: Ty::TInt },
    ]);

    let positions_init: Vec<Val> = (0..8)
        .map(|i| {
            Val::VRec(std::collections::HashMap::from([
                ("x".into(), Val::VInt(i as i64)),
                ("y".into(), Val::VInt(0)),
                ("z".into(), Val::VInt(0)),
            ]))
        })
        .collect();
    let velocities_init: Vec<Val> = (0..8)
        .map(|i| {
            Val::VRec(std::collections::HashMap::from([
                ("x".into(), Val::VInt(1)),
                ("y".into(), Val::VInt(i as i64)),
                ("z".into(), Val::VInt(0)),
            ]))
        })
        .collect();

    App {
        v: 0,
        cells: vec![
            Cell {
                id: CellId("positions".into()),
                ty: Ty::TList(Box::new(vec3rec.clone())),
                init: Some(Val::VList(Ty::TList(Box::new(vec3rec.clone())), positions_init)),
                from: None,
            },
            Cell {
                id: CellId("velocities".into()),
                ty: Ty::TList(Box::new(vec3rec.clone())),
                init: Some(Val::VList(Ty::TList(Box::new(vec3rec.clone())), velocities_init)),
                from: None,
            },
            Cell {
                id: CellId("dt".into()),
                ty: Ty::TInt,
                init: Some(Val::VInt(1)),
                from: None,
            },
        ],
        edges: vec![],
        root: Node {
            id: NodeId("kernel".into()),
            k: NodeKind::NCompute(64, vec![
                leaf_at("pos_bind", "0", NodeKind::NBuffer(CellId("positions".into()), BufferAccess::ReadWrite)),
                leaf_at("vel_bind", "1", NodeKind::NBuffer(CellId("velocities".into()), BufferAccess::Read)),
                leaf_at("dt_bind", "2", NodeKind::NBuffer(CellId("dt".into()), BufferAccess::Uniform)),
                child("loop", "3", NodeKind::NEach(CellId("positions".into()), vec![
                    leaf_at("body", "0", NodeKind::NText(String::from(
                        "let i = gid.x;\nlet p = cell_positions[i];\nlet v = cell_velocities[i];\ncell_positions[i] = vec3<i32>(p.x + v.x * cell_dt, p.y + v.y * cell_dt, p.z + v.z * cell_dt);"
                    ))),
                ])),
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

/// Matrix multiply: C = A * B in a compute shader.
fn generate_matrix_multiply(_settings: &crate::types::GenSettings) -> App {
    let row = |r: i64| Val::VList(Ty::TInt, (0..4).map(|c| Val::VInt(r * 4 + c)).collect());
    let mat_ty = Ty::TList(Box::new(Ty::TInt));

    App {
        v: 0,
        cells: vec![
            Cell {
                id: CellId("a".into()),
                ty: Ty::TList(Box::new(mat_ty.clone())),
                init: Some(Val::VList(Ty::TList(Box::new(mat_ty.clone())), (0..4).map(row).collect())),
                from: None,
            },
            Cell {
                id: CellId("b".into()),
                ty: Ty::TList(Box::new(mat_ty.clone())),
                init: Some(Val::VList(Ty::TList(Box::new(mat_ty.clone())), (0..4).map(row).collect())),
                from: None,
            },
            Cell {
                id: CellId("c".into()),
                ty: Ty::TList(Box::new(mat_ty.clone())),
                init: Some(Val::VList(Ty::TList(Box::new(mat_ty.clone())), vec![
                    Val::VList(Ty::TInt, vec![Val::VInt(0); 4]),
                    Val::VList(Ty::TInt, vec![Val::VInt(0); 4]),
                    Val::VList(Ty::TInt, vec![Val::VInt(0); 4]),
                    Val::VList(Ty::TInt, vec![Val::VInt(0); 4]),
                ])),
                from: None,
            },
            Cell {
                id: CellId("n".into()),
                ty: Ty::TInt,
                init: Some(Val::VInt(4)),
                from: None,
            },
        ],
        edges: vec![],
        root: Node {
            id: NodeId("kernel".into()),
            k: NodeKind::NCompute(64, vec![
                leaf_at("a_bind", "0", NodeKind::NBuffer(CellId("a".into()), BufferAccess::Read)),
                leaf_at("b_bind", "1", NodeKind::NBuffer(CellId("b".into()), BufferAccess::Read)),
                leaf_at("c_bind", "2", NodeKind::NBuffer(CellId("c".into()), BufferAccess::ReadWrite)),
                leaf_at("n_bind", "3", NodeKind::NBuffer(CellId("n".into()), BufferAccess::Uniform)),
                child("loop", "4", NodeKind::NEach(CellId("c".into()), vec![
                    leaf_at("body", "0", NodeKind::NText(String::from(
                        "let row = gid.x;\nvar sum: i32 = 0;\nfor (var k: i32 = 0; k < cell_n; k++) {\n    sum = sum + cell_a[row * cell_n + k] * cell_b[k * cell_n + row];\n}\ncell_c[row] = sum;"
                    ))),
                ])),
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

/// Prefix sum (scan): parallel inclusive scan over an array.
fn generate_prefix_sum(_settings: &crate::types::GenSettings) -> App {
    let data: Vec<Val> = (1..=8).map(|i| Val::VInt(i as i64)).collect();
    let list_ty = Ty::TList(Box::new(Ty::TInt));

    App {
        v: 0,
        cells: vec![
            Cell {
                id: CellId("data".into()),
                ty: list_ty.clone(),
                init: Some(Val::VList(list_ty.clone(), data)),
                from: None,
            },
        ],
        edges: vec![],
        root: Node {
            id: NodeId("kernel".into()),
            k: NodeKind::NCompute(64, vec![
                leaf_at("data_bind", "0", NodeKind::NBuffer(CellId("data".into()), BufferAccess::ReadWrite)),
                child("loop", "1", NodeKind::NEach(CellId("data".into()), vec![
                    leaf_at("body", "0", NodeKind::NText(String::from(
                        "let i = gid.x;\nif (i > 0) {\n    cell_data[i] = cell_data[i] + cell_data[i - 1];\n}"
                    ))),
                ])),
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

/// Image filter: 3x3 box blur over a 2D grid.
fn generate_image_filter(_settings: &crate::types::GenSettings) -> App {
    let px: Vec<Val> = (0..16)
        .map(|i| Val::VInt(if i == 5 || i == 6 || i == 9 || i == 10 { 255 } else { 0 }))
        .collect();
    let list_ty = Ty::TList(Box::new(Ty::TInt));

    App {
        v: 0,
        cells: vec![
            Cell {
                id: CellId("input".into()),
                ty: list_ty.clone(),
                init: Some(Val::VList(list_ty.clone(), px.clone())),
                from: None,
            },
            Cell {
                id: CellId("output".into()),
                ty: list_ty.clone(),
                init: Some(Val::VList(list_ty.clone(), vec![Val::VInt(0); 16])),
                from: None,
            },
            Cell {
                id: CellId("width".into()),
                ty: Ty::TInt,
                init: Some(Val::VInt(4)),
                from: None,
            },
        ],
        edges: vec![],
        root: Node {
            id: NodeId("kernel".into()),
            k: NodeKind::NCompute(64, vec![
                leaf_at("in_bind", "0", NodeKind::NBuffer(CellId("input".into()), BufferAccess::Read)),
                leaf_at("out_bind", "1", NodeKind::NBuffer(CellId("output".into()), BufferAccess::ReadWrite)),
                leaf_at("w_bind", "2", NodeKind::NBuffer(CellId("width".into()), BufferAccess::Uniform)),
                child("loop", "3", NodeKind::NEach(CellId("output".into()), vec![
                    leaf_at("body", "0", NodeKind::NText(String::from(
                        "let i = gid.x;\nlet x = i % cell_width;\nlet y = i / cell_width;\nvar sum: i32 = 0;\nvar count: i32 = 0;\nfor (var dy: i32 = -1; dy <= 1; dy++) {\n    for (var dx: i32 = -1; dx <= 1; dx++) {\n        let nx = x + dx;\n        let ny = y + dy;\n        if (nx >= 0 && nx < cell_width && ny >= 0 && ny < cell_width) {\n            sum = sum + cell_input[ny * cell_width + nx];\n            count = count + 1;\n        }\n    }\n}\ncell_output[i] = sum / count;"
                    ))),
                ])),
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}
