//! Generation — produce IR from prompts.

use crate::ir::*;
use crate::scale::Style;
use std::collections::HashMap;

/// Generate a document from a natural-language prompt.
pub fn generate_from_prompt(prompt: &str, settings: &crate::types::GenSettings) -> App {
    let prompt_lower = prompt.to_lowercase();
    
    if prompt_lower.contains("todo") || prompt_lower.contains("task") {
        generate_todo_app(settings)
    } else if prompt_lower.contains("shop") || prompt_lower.contains("store") || prompt_lower.contains("product") {
        generate_shop_app(settings)
    } else if prompt_lower.contains("blog") || prompt_lower.contains("article") || prompt_lower.contains("post") {
        generate_blog_app(settings)
    } else if prompt_lower.contains("dashboard") || prompt_lower.contains("analytics") || prompt_lower.contains("stats") {
        generate_dashboard_app(settings)
    } else if prompt_lower.contains("profile") || prompt_lower.contains("user") || prompt_lower.contains("account") {
        generate_profile_app(settings)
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
pub fn render_ir_to_html(app: &App) -> String {
    let mut renderer = HtmlRenderer::new();
    renderer.render_app(app)
}

/// A simple HTML renderer that walks the IR tree.
struct HtmlRenderer {
    indent: usize,
}

impl HtmlRenderer {
    fn new() -> Self {
        Self { indent: 0 }
    }

    fn render_app(&mut self, app: &App) -> String {
        self.render_node(&app.root)
    }

    fn render_node(&mut self, node: &Node) -> String {
        match &node.k {
            NodeKind::NStack(dir, rank, kids) => {
                let dir_str = match dir {
                    Dir::DH => "row",
                    Dir::DV => "column",
                };
                let gap = crate::ir::rank_name(*rank);
                let children_html: Vec<String> = kids.iter().map(|c| self.render_child(c)).collect();
                format!(
                    "<div class=\"stack stack-{}\" style=\"flex-direction:{};gap:var(--space-{});\">{}</div>",
                    dir_str,
                    if *dir == Dir::DH { "row" } else { "column" },
                    gap,
                    children_html.join("")
                )
            }
            NodeKind::NText(s) => {
                format!("<span class=\"text\">{}</span>", html_escape(s))
            }
            NodeKind::NButton(label, _) => {
                format!("<button class=\"btn\">{}</button>", html_escape(label))
            }
            NodeKind::NInput(_, placeholder) => {
                format!("<input class=\"input\" placeholder=\"{}\" />", html_escape(placeholder))
            }
            NodeKind::NEach(_, kids) => {
                let template = if let Some(first) = kids.first() {
                    self.render_child(first)
                } else {
                    String::new()
                };
                format!("<div class=\"each\">{}</div>", template)
            }
            NodeKind::NImg(src, alt) => {
                format!("<img class=\"img\" src=\"{}\" alt=\"{}\" />", html_escape(src), html_escape(alt))
            }
            NodeKind::NGrid(cols, rank, kids) => {
                let children_html: Vec<String> = kids.iter().map(|c| self.render_child(c)).collect();
                let col_count = crate::ir::cols_count(*cols);
                format!(
                    "<div class=\"grid\" style=\"grid-template-columns:repeat({},1fr);gap:var(--space-{});\">{}</div>",
                    col_count,
                    crate::ir::rank_name(*rank),
                    children_html.join("")
                )
            }
            NodeKind::NScreen(_, kids) => {
                let children_html: Vec<String> = kids.iter().map(|c| self.render_child(c)).collect();
                format!("<div class=\"screen\">{}</div>", children_html.join(""))
            }
            NodeKind::NCheckout(label, _) => {
                format!("<button class=\"btn btn-checkout\">{}</button>", html_escape(label))
            }
        }
    }

    fn render_child(&mut self, child: &ChildEntry) -> String {
        let node = Node {
            id: child.id.clone(),
            k: child.k.clone(),
            style: child.style,
            role: child.role,
        };
        self.render_node(&node)
    }
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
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

fn generate_blog_app(_settings: &crate::types::GenSettings) -> App {
    App {
        v: 0,
        cells: vec![],
        edges: vec![],
        root: Node {
            id: NodeId("root".into()),
            k: NodeKind::NStack(Dir::DV, SpaceRank::Page, vec![
                ChildEntry {
                    id: NodeId("title".into()),
                    pos: "0".into(),
                    k: NodeKind::NText("Blog".into()),
                    style: Style {
                        step: Some(crate::scale::TypeStep::Ts7),
                        weight: Some(crate::scale::Weight::WtBold),
                        ..Default::default()
                    },
                    role: Role::RHead,
                    x: None, y: None, w: None, h: None,
                },
                ChildEntry {
                    id: NodeId("article".into()),
                    pos: "1".into(),
                    k: NodeKind::NText("First post content…".into()),
                    style: Style {
                        measure: Some(crate::scale::Measure::MeText),
                        ..Default::default()
                    },
                    role: Role::RBody,
                    x: None, y: None, w: None, h: None,
                },
            ]),
            style: Default::default(),
            role: Role::RNone,
        },
        clock: None,
    }
}

fn generate_dashboard_app(_settings: &crate::types::GenSettings) -> App {
    App {
        v: 0,
        cells: vec![],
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
                    k: NodeKind::NGrid(Cols::C4, SpaceRank::GroupPad, vec![
                        ChildEntry {
                            id: NodeId("s1".into()),
                            pos: "0".into(),
                            k: NodeKind::NStack(Dir::DV, SpaceRank::Within, vec![
                                ChildEntry {
                                    id: NodeId("s1_v".into()),
                                    pos: "0".into(),
                                    k: NodeKind::NText("1,234".into()),
                                    style: Style {
                                        step: Some(crate::scale::TypeStep::Ts5),
                                        weight: Some(crate::scale::Weight::WtBold),
                                        ..Default::default()
                                    },
                                    role: Role::RVal,
                                    x: None, y: None, w: None, h: None,
                                },
                                ChildEntry {
                                    id: NodeId("s1_l".into()),
                                    pos: "1".into(),
                                    k: NodeKind::NText("Users".into()),
                                    style: Style {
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

fn generate_profile_app(_settings: &crate::types::GenSettings) -> App {
    App {
        v: 0,
        cells: vec![],
        edges: vec![],
        root: Node {
            id: NodeId("root".into()),
            k: NodeKind::NStack(Dir::DV, SpaceRank::Page, vec![
                ChildEntry {
                    id: NodeId("name".into()),
                    pos: "0".into(),
                    k: NodeKind::NText("User Name".into()),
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
                    pos: "1".into(),
                    k: NodeKind::NText("Bio goes here…".into()),
                    style: Default::default(),
                    role: Role::RBody,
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
    App {
        v: 0,
        cells: vec![],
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
                            k: NodeKind::NText("Generated by Valoric — a typed document compiler.".into()),
                            style: Style {
                                step: Some(crate::scale::TypeStep::Ts2),
                                fg: Some(crate::scale::Paint::PRole(crate::scale::ColorRole::CrGrammar)),
                                ..Default::default()
                            },
                            role: Role::RBody,
                            x: None, y: None, w: None, h: None,
                        },
                        ChildEntry {
                            id: NodeId("cta".into()),
                            pos: "2".into(),
                            k: NodeKind::NButton("Get Started".into(), ActionData::ASet(CellId("x".into()), Val::VBool(true))),
                            style: Default::default(),
                            role: Role::RNone,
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
