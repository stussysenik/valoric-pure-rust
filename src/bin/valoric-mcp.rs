//! Valoric MCP server — the AI-agent surface.
//!
//! Speaks the Model Context Protocol (MCP) over stdio: JSON-RPC 2.0, no
//! framing, line-delimited. Any MCP client (Claude Desktop, Cursor, VS Code,
//! a custom harness) can drive the valoric kernel through these tools:
//!
//!   valoric_generate  — prompt → IR → emit → rendered output
//!   valoric_emit      — IR JSON + target → rendered output
//!   valoric_inspect   — prompt → IR stats (cells, edges, root kind)
//!   valoric_diff      — two IR JSONs → structural diff report
//!   valoric_blank     — empty document IR
//!   valoric_registry  — list available emit targets
//!
//! Run: valoric-mcp
//! Wire it into an MCP client config:
//!   { "command": "valoric-mcp", "args": [], "env": {} }

use std::io::{self, BufRead, Write};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use valoric::gen::{create_blank_doc, generate_from_prompt};
use valoric::types::{GenLength, GenScope, GenStyle, GenSettings};

// ---------------------------------------------------------------------------
// JSON-RPC 2.0 types
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
struct Request {
    #[serde(default)]
    id: Value,
    #[serde(default)]
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Debug, Serialize)]
struct Response {
    jsonrpc: &'static str,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<ErrorObj>,
}

#[derive(Debug, Serialize)]
struct ErrorObj {
    code: i64,
    message: String,
}

#[derive(Debug, Serialize)]
struct ToolDescription {
    name: String,
    description: String,
    input_schema: Value,
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let req: Request = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(e) => {
                let resp = Response {
                    jsonrpc: "2.0",
                    id: Value::Null,
                    result: None,
                    error: Some(ErrorObj {
                        code: -32700,
                        message: format!("parse error: {e}"),
                    }),
                };
                send(&mut stdout, &resp)?;
                continue;
            }
        };

        let resp = dispatch(&req);
        send(&mut stdout, &resp)?;
    }

    Ok(())
}

fn send(stdout: &mut io::Stdout, resp: &Response) -> io::Result<()> {
    let json = serde_json::to_string(resp).unwrap_or_default();
    writeln!(stdout, "{}", json)?;
    stdout.flush()?;
    Ok(())
}

fn dispatch(req: &Request) -> Response {
    let id = req.id.clone();
    match req.method.as_str() {
        "initialize" => Response {
            jsonrpc: "2.0",
            id,
            result: Some(serde_json::json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "valoric-mcp",
                    "version": env!("CARGO_PKG_VERSION"),
                }
            })),
            error: None,
        },
        "tools/list" => Response {
            jsonrpc: "2.0",
            id,
            result: Some(serde_json::json!({ "tools": tool_list() })),
            error: None,
        },
        "tools/call" => {
            let name = req.params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = req.params.get("arguments").cloned().unwrap_or(Value::Null);
            match call_tool(name, &args) {
                Ok(val) => Response {
                    jsonrpc: "2.0",
                    id,
                    result: Some(serde_json::json!({
                        "content": [{ "type": "text", "text": val }]
                    })),
                    error: None,
                },
                Err(msg) => Response {
                    jsonrpc: "2.0",
                    id,
                    result: None,
                    error: Some(ErrorObj {
                        code: -32602,
                        message: msg,
                    }),
                },
            }
        }
        "shutdown" => Response {
            jsonrpc: "2.0",
            id,
            result: Some(Value::Null),
            error: None,
        },
        "exit" => std::process::exit(0),
        _ => Response {
            jsonrpc: "2.0",
            id,
            result: None,
            error: Some(ErrorObj {
                code: -32601,
                message: format!("method not found: {}", req.method),
            }),
        },
    }
}

// ---------------------------------------------------------------------------
// Tool registry
// ---------------------------------------------------------------------------

fn tool_list() -> Vec<ToolDescription> {
    vec![
        ToolDescription {
            name: "valoric_generate".into(),
            description: "Generate a document from a natural-language prompt and emit it to a target format. Targets: html, wgsl, threejs, react, unreal, blender.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "prompt": { "type": "string", "description": "Natural-language description of the document to generate." },
                    "target": { "type": "string", "description": "Emit target: html, wgsl, threejs, react, unreal, blender. Default: html.", "enum": ["html", "wgsl", "threejs", "react", "unreal", "blender"] },
                    "style": { "type": "string", "description": "Visual style: clean, professional, playful, editorial. Default: clean.", "enum": ["clean", "professional", "playful", "editorial"] },
                    "length": { "type": "string", "description": "Document length: minimal, standard, detailed, comprehensive. Default: standard.", "enum": ["minimal", "standard", "detailed", "comprehensive"] }
                },
                "required": ["prompt"]
            }),
        },
        ToolDescription {
            name: "valoric_emit".into(),
            description: "Emit an existing IR JSON document to a target format.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "ir_json": { "type": "string", "description": "The IR document as a JSON string." },
                    "target": { "type": "string", "description": "Emit target. Default: html.", "enum": ["html", "wgsl", "threejs", "react", "unreal", "blender"] }
                },
                "required": ["ir_json"]
            }),
        },
        ToolDescription {
            name: "valoric_inspect".into(),
            description: "Generate IR from a prompt and return its structure (cells, edges, root kind) without rendering.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "prompt": { "type": "string", "description": "Natural-language prompt." }
                },
                "required": ["prompt"]
            }),
        },
        ToolDescription {
            name: "valoric_diff".into(),
            description: "Structural diff between two IR JSON documents. Returns a human-readable report.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "ir_a": { "type": "string", "description": "First IR document as JSON string." },
                    "ir_b": { "type": "string", "description": "Second IR document as JSON string." }
                },
                "required": ["ir_a", "ir_b"]
            }),
        },
        ToolDescription {
            name: "valoric_blank".into(),
            description: "Create a blank document IR and return it as JSON.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {}
            }),
        },
        ToolDescription {
            name: "valoric_registry".into(),
            description: "List all registered emit targets and their skins.".into(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {}
            }),
        },
    ]
}

fn call_tool(name: &str, args: &Value) -> Result<String, String> {
    match name {
        "valoric_generate" => {
            let prompt = str_field(args, "prompt")?;
            let target = str_field_opt(args, "target").unwrap_or_else(|| "html".into());
            let style = parse_style(&str_field_opt(args, "style").unwrap_or_else(|| "clean".into()))?;
            let length = parse_length(&str_field_opt(args, "length").unwrap_or_else(|| "standard".into()))?;
            let settings = GenSettings {
                scope: GenScope::Greenfield,
                length,
                style,
            };
            let ir = generate_from_prompt(&prompt, &settings);
            let rendered = valoric::render_with_target(&ir, &target);
            Ok(rendered)
        }
        "valoric_emit" => {
            let ir_json = str_field(args, "ir_json")?;
            let target = str_field_opt(args, "target").unwrap_or_else(|| "html".into());
            let ir: valoric::ir::App = serde_json::from_str(&ir_json)
                .map_err(|e| format!("parse IR: {e}"))?;
            let rendered = valoric::render_with_target(&ir, &target);
            Ok(rendered)
        }
        "valoric_inspect" => {
            let prompt = str_field(args, "prompt")?;
            let settings = GenSettings {
                scope: GenScope::Greenfield,
                length: GenLength::Standard,
                style: GenStyle::Clean,
            };
            let ir = generate_from_prompt(&prompt, &settings);
            let root_kind = match &ir.root.k {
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
            };
            Ok(format!(
                "IR for: {prompt}\n  cells:      {}\n  edges:      {}\n  root kind:  {}\n  version:    {}",
                ir.cells.len(),
                ir.edges.len(),
                root_kind,
                ir.v,
            ))
        }
        "valoric_diff" => {
            let a = str_field(args, "ir_a")?;
            let b = str_field(args, "ir_b")?;
            let report = valoric::gen::diff_documents_str(&a, &b);
            Ok(report)
        }
        "valoric_blank" => {
            let ir = create_blank_doc();
            serde_json::to_string_pretty(&ir).map_err(|e| format!("serialize: {e}"))
        }
        "valoric_registry" => {
            let reg = valoric::emit::registry();
            let mut lines = Vec::new();
            for t in &reg {
                let probe = (t.make)();
                lines.push(format!(
                    "{:<8} .{:<4} skins: {}",
                    t.name,
                    probe.ext(),
                    t.skins.join(", ")
                ));
            }
            Ok(lines.join("\n"))
        }
        _ => Err(format!("unknown tool: {name}")),
    }
}

// ---------------------------------------------------------------------------
// Field helpers
// ---------------------------------------------------------------------------

fn str_field(args: &Value, key: &str) -> Result<String, String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(String::from)
        .ok_or_else(|| format!("missing required field: {key}"))
}

fn str_field_opt(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(|v| v.as_str()).map(String::from)
}

fn parse_style(s: &str) -> Result<GenStyle, String> {
    match s {
        "clean" => Ok(GenStyle::Clean),
        "professional" => Ok(GenStyle::Professional),
        "playful" => Ok(GenStyle::Playful),
        "editorial" => Ok(GenStyle::Editorial),
        _ => Err(format!("unknown style: {s} (clean, professional, playful, editorial)")),
    }
}

fn parse_length(s: &str) -> Result<GenLength, String> {
    match s {
        "minimal" => Ok(GenLength::Minimal),
        "standard" => Ok(GenLength::Standard),
        "detailed" => Ok(GenLength::Detailed),
        "comprehensive" => Ok(GenLength::Comprehensive),
        _ => Err(format!("unknown length: {s} (minimal, standard, detailed, comprehensive)")),
    }
}
