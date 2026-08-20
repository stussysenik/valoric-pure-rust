//! Valoric shell — the headless compiler.
//!
//! Exposes the full pipeline without a browser: prompt → IR → emit → file.
//! The same `valoric` kernel drives the Leptos GUI; this binary is the
//! deterministic, scriptable surface — CI, batch generation, and the
//! reproducible core that the GUI is a projection of.
//!
//!   valoric-shell generate "a todo app" -o out.html
//!   valoric-shell emit     ./doc.json      -o out.html
//!   valoric-shell inspect  "a shop homepage"
//!   valoric-shell blank                     -o out.html
//!   valoric-shell registry

use std::fs;
use std::path::PathBuf;

use valoric::gen::{create_blank_doc, generate_from_prompt};
use valoric::types::{GenLength, GenScope, GenStyle, GenSettings};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    match args.remove(0).as_str() {
        "generate" => cmd_generate(&args),
        "emit" => cmd_emit(&args),
        "inspect" => cmd_inspect(&args),
        "blank" => cmd_blank(&args),
        "registry" => cmd_registry(),
        "diff" => cmd_diff(&args),
        _ => usage(),
    }
}

fn usage() -> ! {
    eprintln!(
        "valoric-shell — the headless compiler\n\n\
         USAGE:\n\
         \x20   valoric-shell generate <prompt...> [-o FILE]\n\
         \x20   valoric-shell emit     <doc.json>   [-o FILE]\n\
         \x20   valoric-shell inspect  <prompt...>\n\
         \x20   valoric-shell diff     <a.json> <b.json>\n\
         \x20   valoric-shell blank                 [-o FILE]\n\
         \x20   valoric-shell registry"
    );
    std::process::exit(1);
}

/// Split a positional arg list into (positionals, value of `-o`/`--output`).
fn split_args(args: &[String]) -> (Vec<String>, Option<PathBuf>) {
    let mut pos = Vec::new();
    let mut out = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "-o" || args[i] == "--output" {
            if let Some(v) = args.get(i + 1) {
                out = Some(PathBuf::from(v));
                i += 2;
                continue;
            }
        }
        pos.push(args[i].clone());
        i += 1;
    }
    (pos, out)
}

fn render_html(ir: &valoric::ir::App) -> String {
    valoric::render_html(ir)
}

fn render_with_target(ir: &valoric::ir::App, target: &str) -> String {
    valoric::render_with_target(ir, target)
}

fn ir_name(ir: &valoric::ir::App) -> String {
    match &ir.root.k {
        valoric::ir::NodeKind::NStack(_, _, kids) => kids
            .iter()
            .find_map(|c| match &c.k {
                valoric::ir::NodeKind::NText(s) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_else(|| "untitled".into()),
        _ => "untitled".into(),
    }
}

fn write_html(path: &std::path::Path, html: &str, label: &str) {
    fs::write(path, html).unwrap_or_else(|e| die(&format!("write {}: {}", path.display(), e)));
    println!("{label} → {}", path.display());
}

fn cmd_generate(args: &[String]) {
    let (pos, out) = split_args(args);
    let prompt = pos.join(" ");
    if prompt.is_empty() {
        die("generate requires a prompt");
    }
    let settings = GenSettings {
        scope: GenScope::Greenfield,
        length: GenLength::Standard,
        style: GenStyle::Clean,
    };
    let ir = generate_from_prompt(&prompt, &settings);
    let path = out.unwrap_or_else(|| "valoric-out.html".into());
    let ext = path.extension().and_then(|e| e.to_str());
    if ext == Some("json") {
        let json = serde_json::to_string_pretty(&ir).unwrap_or_else(|e| die(&format!("serialize IR: {e}")));
        fs::write(&path, &json).unwrap_or_else(|e| die(&format!("write {}: {}", path.display(), e)));
        println!("generated {} ({} cells, {} edges) → {} (IR JSON)", ir_name(&ir), ir.cells.len(), ir.edges.len(), path.display());
        return;
    }
    // Pick emit target by extension.
    let target_name = match ext {
        Some("wgsl") => "wgsl",
        Some("js") => "threejs",
        Some("jsx") => "react",
        Some("tsx") => "react",
        Some("ujson") => "unreal",
        Some("py") => "blender",
        _ => "html",
    };
    let rendered = render_with_target(&ir, target_name);
    write_html(&path, &rendered, &format!("generated {} ({} cells, {} edges)", ir_name(&ir), ir.cells.len(), ir.edges.len()));
}

fn cmd_emit(args: &[String]) {
    let (pos, out) = split_args(args);
    let input = pos.first().map(PathBuf::from).unwrap_or_else(|| die("emit requires <doc.json>"));
    let json = fs::read_to_string(&input).unwrap_or_else(|e| die(&format!("read {}: {}", input.display(), e)));
    let ir: valoric::ir::App = serde_json::from_str(&json).unwrap_or_else(|e| die(&format!("parse IR: {e}")));
    let rendered = render_html(&ir);
    let path = out.unwrap_or_else(|| "valoric-out.html".into());
    write_html(&path, &rendered, &format!("emitted {} ({} cells)", ir_name(&ir), ir.cells.len()));
}

fn cmd_inspect(args: &[String]) {
    let (pos, _) = split_args(args);
    let prompt = pos.join(" ");
    if prompt.is_empty() {
        die("inspect requires a prompt");
    }
    let settings = GenSettings {
        scope: GenScope::Greenfield,
        length: GenLength::Standard,
        style: GenStyle::Clean,
    };
    let ir = generate_from_prompt(&prompt, &settings);
    println!("IR for: {prompt}");
    println!("  name:        {}", ir_name(&ir));
    println!("  version:     {}", ir.v);
    println!("  cells:       {}", ir.cells.len());
    println!("  data edges:  {}", ir.edges.len());
    println!("  root kind:   {}", root_kind(&ir));
    println!("  serializes:  {}", serde_json::to_string(&ir).is_ok());
}

fn root_kind(ir: &valoric::ir::App) -> &'static str {
    match &ir.root.k {
        valoric::ir::NodeKind::NStack(_, _, _) => "stack",
        valoric::ir::NodeKind::NText(_) => "text",
        valoric::ir::NodeKind::NButton(_, _) => "button",
        valoric::ir::NodeKind::NInput(_, _) => "input",
        valoric::ir::NodeKind::NEach(_, _) => "each",
        valoric::ir::NodeKind::NImg(_, _) => "img",
        valoric::ir::NodeKind::NGrid(_, _, _) => "grid",
        valoric::ir::NodeKind::NScreen(_, _) => "screen",
        valoric::ir::NodeKind::NCheckout(_, _) => "checkout",
        valoric::ir::NodeKind::NCompute(_, _) => "compute",
        valoric::ir::NodeKind::NBuffer(_, _) => "buffer",
    }
}

fn cmd_blank(args: &[String]) {
    let (_, out) = split_args(args);
    let ir = create_blank_doc();
    let rendered = render_html(&ir);
    let path = out.unwrap_or_else(|| "blank.html".into());
    write_html(&path, &rendered, "wrote blank document");
}

fn cmd_diff(args: &[String]) {
    let (pos, _) = split_args(args);
    let a = pos.first().map(PathBuf::from).unwrap_or_else(|| die("diff requires <a.json>"));
    let b = pos.get(1).map(PathBuf::from).unwrap_or_else(|| die("diff requires <b.json>"));
    let ja = fs::read_to_string(&a).unwrap_or_else(|e| die(&format!("read {}: {}", a.display(), e)));
    let jb = fs::read_to_string(&b).unwrap_or_else(|e| die(&format!("read {}: {}", b.display(), e)));
    let ir_a: valoric::ir::App = serde_json::from_str(&ja).unwrap_or_else(|e| die(&format!("parse {a}: {e}", a = a.display())));
    let ir_b: valoric::ir::App = serde_json::from_str(&jb).unwrap_or_else(|e| die(&format!("parse {b}: {e}", b = b.display())));
    let result = valoric::gen::diff_documents(&ir_a, &ir_b);
    println!("{}", result.report());
}

fn cmd_registry() {
    let reg = valoric::emit::registry();
    println!("{} registered target(s):", reg.len());
    for t in &reg {
        let probe = (t.make)();
        println!(
            "  {:<8} .{:<4} skins: {}",
            t.name,
            probe.ext(),
            t.skins.join(", ")
        );
    }
}

fn die(msg: &str) -> ! {
    eprintln!("valoric-shell: {msg}");
    std::process::exit(1);
}
