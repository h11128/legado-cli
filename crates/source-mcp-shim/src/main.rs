//! `legado-mcp`: stdio MCP entry point for Claude / Cursor / Codex.
//!
//! Reads newline-delimited JSON-RPC from stdin and runs `source-cli mcp relay`
//! once per message (message on its stdin, replies on its stdout). All phone
//! logic lives in source-cli, so `cargo install` of a new source-cli applies on
//! the next call and the source-cli exe is never held open by a running agent.

use std::io::{self, BufRead, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::{json, Value};

/// `LEGADO_SOURCE_CLI`, else `source-cli` next to this exe, else PATH.
fn source_cli() -> PathBuf {
    if let Ok(p) = std::env::var("LEGADO_SOURCE_CLI") {
        return PathBuf::from(p);
    }
    let name = if cfg!(windows) {
        "source-cli.exe"
    } else {
        "source-cli"
    };
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join(name)))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from(name))
}

fn relay(cli: &PathBuf, line: &str) -> Result<Vec<String>, String> {
    let mut cmd = Command::new(cli);
    cmd.args(["mcp", "relay"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit()); // lands in the agent's MCP log
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("cannot start {}: {e}", cli.display()))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(line.as_bytes())
            .map_err(|e| format!("relay stdin: {e}"))?;
    } // dropped → EOF for the relay
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut out);
    }
    let status = child.wait().map_err(|e| format!("relay wait: {e}"))?;
    let lines: Vec<String> = out
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    if lines.is_empty() && !status.success() {
        return Err(format!("source-cli mcp relay exited with {status}"));
    }
    Ok(lines)
}

fn main() {
    let cli = Arc::new(source_cli());
    let out = Arc::new(Mutex::new(io::stdout()));
    let mut inflight: Vec<thread::JoinHandle<()>> = Vec::new();
    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim().to_string();
        if line.is_empty() {
            continue;
        }
        let msg: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let (cli, out) = (Arc::clone(&cli), Arc::clone(&out));
        // `initialize` must finish (and store its session) before later calls reuse it.
        let serial = msg.get("method").and_then(Value::as_str) == Some("initialize");
        let job = move || {
            let replies = relay(&cli, &line).unwrap_or_else(|e| match msg.get("id") {
                Some(id) if !id.is_null() => vec![json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": {"code": -32000, "message": e},
                })
                .to_string()],
                _ => {
                    eprintln!("[legado-mcp] {e}");
                    Vec::new()
                }
            });
            let mut w = out.lock().expect("stdout lock");
            for r in replies {
                let _ = writeln!(w, "{r}");
            }
            let _ = w.flush();
        };
        if serial {
            job();
        } else {
            inflight.retain(|h| !h.is_finished());
            inflight.push(thread::spawn(job));
        }
    }
    for h in inflight {
        let _ = h.join();
    }
}
