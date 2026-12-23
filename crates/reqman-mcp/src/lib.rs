//! reqman's MCP server: JSON-RPC 2.0 messages, one per line, on the
//! standard input and output of `reqman mcp`, which an agent's host starts
//! (ADR-AGENT.PROTOCOL-01, SDS-AGENT.SURFACES-01).
//!
//! Each tool is an operation, named after its group and its verb. In this
//! release the tools call the operations library directly, as the commands
//! do; the design generates both from the service's OpenAPI document.

// IMP-MCP.SERVER-01: satisfy SDS-AGENT.SURFACES-01 partial: tools named by group and verb, a tool that lists the groups, the standard input and output; the tools are written by hand rather than generated from an OpenAPI document, and the service's endpoint is left for later
// IMP-MCP.DESCRIBE-01: trace FRE-AGENT.DESCRIBE-01 each tool with its description and the schema of its inputs
// IMP-MCP.REFUSAL-01: trace FRE-AGENT.REFUSAL-01 a refused call returns the reason, as a tool error

use reqman_ops::reqman_core::format;
use reqman_ops::reqman_core::ident::{Ident, Key};
use reqman_ops::reqman_core::impact::impact;
use reqman_ops::reqman_core::records::write_record;
use reqman_ops::reqman_core::render::{context, ContextRequest, Direction};
use reqman_ops::{new_record_id, now_iso, text, Workspace};
use serde_json::{json, Value};
use std::io::{BufRead, Write};

struct Tool {
    name: &'static str,
    group: &'static str,
    description: &'static str,
    schema: fn() -> Value,
}

fn obj(props: Value, required: &[&str]) -> Value {
    json!({ "type": "object", "properties": props, "required": required })
}

const TOOLS: &[Tool] = &[
    Tool {
        name: "artifacts_get",
        group: "artifacts",
        description: "An artifact and its neighbourhood as Markdown: its body, relationships, coverage obligations and marks, the obligations of other artifacts that name it, and the related artifacts up the chain, down it or both, to a depth. With max_bytes, the answer is paged; pass the returned cursor to get the next page.",
        schema: || obj(json!({
            "id": { "type": "string", "description": "An identifier, such as FRE-MODEL.GRAMMAR-02, or a key without its version." },
            "depth": { "type": "integer", "minimum": 0, "default": 1 },
            "direction": { "type": "string", "enum": ["up", "down", "both"], "default": "both" },
            "max_bytes": { "type": "integer", "minimum": 1 },
            "cursor": { "type": "integer", "minimum": 0 }
        }), &["id"]),
    },
    Tool {
        name: "artifacts_search",
        group: "artifacts",
        description: "The artifacts whose identifier, title or body hold every term, letter case aside.",
        schema: || obj(json!({ "terms": { "type": "array", "items": { "type": "string" } } }), &["terms"]),
    },
    Tool {
        name: "specification_overview",
        group: "specification",
        description: "The specification in figures: artifacts by type, status and domain.",
        schema: || obj(json!({}), &[]),
    },
    Tool {
        name: "specification_check",
        group: "specification",
        description: "The checks of the working copy: unmet obligations, the plan, unaccounted artifacts, orphans, open items and breaches. With base, the check of the change from that revision, as continuous integration runs it.",
        schema: || obj(json!({ "base": { "type": "string", "description": "A revision, such as origin/main." } }), &[]),
    },
    Tool {
        name: "specification_rules",
        group: "specification",
        description: "The project's authoring rules: its artifact types and each rule, with its explanation, an example of a breach and of its fix, and whether it blocks a change.",
        schema: || obj(json!({}), &[]),
    },
    Tool {
        name: "impact_get",
        group: "impact",
        description: "The dependents that altering the given artifacts reaches, each with a shortest chain, and their citations in the code.",
        schema: || obj(json!({
            "ids": { "type": "array", "items": { "type": "string" } },
            "depth": { "type": "integer", "minimum": 0, "default": 0 }
        }), &["ids"]),
    },
    Tool {
        name: "impact_suspects",
        group: "impact",
        description: "The suspect artifacts, each with the alterations not yet reviewed, and the agents' reviews that wait for a human user's approval.",
        schema: || obj(json!({}), &[]),
    },
    Tool {
        name: "impact_review",
        group: "impact",
        description: "Records the agent's review of a suspect artifact, answering one alteration: the verdict that it still holds, or that a change set revises it. The review of an accepted or implemented artifact waits for a human user's approval. The record is a file of the working copy, which reaches the main line with the next change.",
        schema: || obj(json!({
            "dependent": { "type": "string" },
            "answers": { "type": "string", "description": "The altered artifact at the version the alteration produced." },
            "verdict": { "type": "string", "enum": ["holds", "revised"] },
            "agent": { "type": "string", "description": "The agent's name and version." }
        }), &["dependent", "answers", "verdict", "agent"]),
    },
    Tool {
        name: "code_citations",
        group: "code",
        description: "The citations of artifacts in the governed system's code: implementation markers, test names and mentions, with their files and lines.",
        schema: || obj(json!({ "id": { "type": "string" } }), &[]),
    },
    Tool {
        name: "history_get",
        group: "history",
        description: "The versions of an artifact on the main line, with the commit, author and time of each.",
        schema: || obj(json!({ "id": { "type": "string" } }), &["id"]),
    },
    Tool {
        name: "groups_list",
        group: "groups",
        description: "Every group of tools, with its operations.",
        schema: || obj(json!({}), &[]),
    },
];

fn key_of(id: &str) -> Result<Key, String> {
    Ident::parse(id)
        .map(|i| i.key)
        .or_else(|_| Key::parse(id))
        .map_err(|e| format!("{id}: {e}"))
}

fn str_arg<'a>(args: &'a Value, name: &str) -> Result<&'a str, String> {
    args.get(name).and_then(Value::as_str).ok_or_else(|| format!("the argument `{name}` is required"))
}

/// Calls a tool, returning its text, or the reason it refused.
pub fn call(ws: &Workspace, name: &str, args: &Value) -> Result<String, String> {
    let loaded = ws.load()?;
    let state = &loaded.state;
    match name {
        "artifacts_get" => {
            let cites = ws.citations(state, None)?;
            let (marks, _) = ws.marks(state)?;
            let req = ContextRequest {
                id: str_arg(args, "id")?.to_string(),
                depth: args.get("depth").and_then(Value::as_u64).unwrap_or(1) as u32,
                direction: args
                    .get("direction")
                    .and_then(Value::as_str)
                    .map(|d| Direction::parse(d).ok_or_else(|| format!("unknown direction {d}")))
                    .transpose()?
                    .unwrap_or(Direction::Both),
                max_bytes: args.get("max_bytes").and_then(Value::as_u64).map(|n| n as usize),
                start: args.get("cursor").and_then(Value::as_u64).unwrap_or(0) as usize,
            };
            let page = context(state, &cites, &marks, &req)?;
            let mut out = page.markdown;
            if let Some(next) = page.next {
                out.push_str(&format!("\n\n(More: call again with cursor {next}"));
                if let Some(size) = page.next_size {
                    out.push_str(&format!(" and max_bytes of at least {size}"));
                }
                out.push_str(".)\n");
            }
            Ok(out)
        }
        "artifacts_search" => {
            let terms: Vec<String> = args
                .get("terms")
                .and_then(Value::as_array)
                .ok_or("the argument `terms` is required")?
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            Ok(text::search(state, &terms))
        }
        "specification_overview" => Ok(text::overview(state)),
        "specification_check" => match args.get("base").and_then(Value::as_str) {
            Some(base) => Ok(text::change_text(&ws.check_change(base, None, true)?)),
            None => Ok(ws.check(None)?.render_text()),
        },
        "specification_rules" => Ok(text::rules_text(&state.project)),
        "impact_get" => {
            let keys = args
                .get("ids")
                .and_then(Value::as_array)
                .ok_or("the argument `ids` is required")?
                .iter()
                .filter_map(Value::as_str)
                .map(|id| Ok(state.current(&key_of(id)?)))
                .collect::<Result<Vec<Key>, String>>()?;
            let depth = args.get("depth").and_then(Value::as_u64).unwrap_or(0) as u32;
            let cites = ws.citations(state, None)?;
            Ok(text::impact(state, &keys, &impact(state, &keys, depth, &cites)))
        }
        "impact_suspects" => {
            let (open, waiting) = ws.marks(state)?;
            Ok(text::suspects(state, &open, &waiting))
        }
        "impact_review" => {
            let dependent = key_of(str_arg(args, "dependent")?)?;
            let dep = state.holder(&dependent).ok_or_else(|| format!("the specification holds no {dependent}"))?;
            let answers = Ident::parse(str_arg(args, "answers")?).map_err(|e| e.to_string())?;
            let verdict = str_arg(args, "verdict")?;
            if verdict != "holds" && verdict != "revised" {
                return Err("the verdict is `holds` or `revised`".to_string());
            }
            let agent = str_arg(args, "agent")?;
            let id = new_record_id();
            let path = format::record_path("review", &id);
            ws.write_spec_file(
                &path,
                &write_record(&[
                    ("dependent", dep.id.to_string()),
                    ("answers", answers.to_string()),
                    ("verdict", verdict.to_string()),
                    ("reviewer", agent.to_string()),
                    ("time", now_iso()),
                    ("agent", agent.to_string()),
                ]),
            )?;
            Ok(format!("Recorded the review {id} in {path}."))
        }
        "code_citations" => {
            let cites = ws.citations(state, None)?;
            let filter = args.get("id").and_then(Value::as_str).map(key_of).transpose()?.map(|k| state.current(&k));
            Ok(text::citations_text(&cites, filter.as_ref()))
        }
        "history_get" => {
            let key = key_of(str_arg(args, "id")?)?;
            Ok(text::history_text(&ws.history(&key, state)?))
        }
        "groups_list" => {
            let mut out = String::new();
            let mut groups: Vec<&str> = TOOLS.iter().map(|t| t.group).collect();
            groups.dedup();
            for g in groups {
                let names: Vec<&str> = TOOLS.iter().filter(|t| t.group == g).map(|t| t.name).collect();
                out.push_str(&format!("- {g}: {}\n", names.join(", ")));
            }
            Ok(out)
        }
        other => Err(format!("no tool {other}")),
    }
}

fn respond(out: &mut impl Write, id: &Value, result: Result<Value, (i64, String)>) -> std::io::Result<()> {
    let msg = match result {
        Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
        Err((code, message)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }),
    };
    writeln!(out, "{msg}")?;
    out.flush()
}

/// Serves MCP on `input` and `output` until the input ends.
pub fn serve(ws: &Workspace, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(&line) {
            Ok(m) => m,
            Err(e) => {
                respond(&mut output, &Value::Null, Err((-32700, format!("parse error: {e}"))))?;
                continue;
            }
        };
        let Some(id) = msg.get("id").cloned() else {
            continue; // A notification, such as notifications/initialized.
        };
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let result = match method {
            "initialize" => Ok(json!({
                "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or("2025-06-18"),
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "reqman", "version": reqman_ops::reqman_core::RELEASE },
                "instructions": "reqman holds a specification as code. Read an artifact with artifacts_get before you implement or change it; check your change with specification_check before you open a pull request; cite the artifacts you implement with implementation markers in the code."
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({
                "tools": TOOLS.iter().map(|t| json!({
                    "name": t.name,
                    "description": t.description,
                    "inputSchema": (t.schema)(),
                })).collect::<Vec<_>>()
            })),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                let (text, is_error) = match call(ws, name, &args) {
                    Ok(t) => (t, false),
                    Err(e) => (e, true),
                };
                Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": is_error }))
            }
            other => Err((-32601, format!("no method {other}"))),
        };
        respond(&mut output, &id, result)?;
    }
    Ok(())
}
