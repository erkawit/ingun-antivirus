//! What AI tools on this computer start by themselves.
//!
//! An AI agent works with the rights of the user. Besides the programs that it runs when it is asked, it starts others
//! every time it opens: MCP servers, which give it tools, and hooks, commands that run before or after each step. A
//! page that tricks the agent can get it to add one of these, and whatever it names then runs again and again, with
//! nobody watching. So they belong to the deep check like tasks and services. Only reads, like starts.rs.

use crate::starts::{All, Start};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

/// The files of the settings, where each tool keeps them for the user.
fn places(home: &Path, config: &Path) -> Vec<(&'static str, PathBuf)> {
    vec![
        ("Claude", config.join("Claude").join("claude_desktop_config.json")),
        ("Claude Code", home.join(".claude.json")),
        ("Claude Code", home.join(".claude").join("settings.json")),
        ("Cursor", home.join(".cursor").join("mcp.json")),
        ("Cursor", home.join(".cursor").join("hooks.json")),
        ("Windsurf", home.join(".codeium").join("windsurf").join("mcp_config.json")),
        ("Gemini CLI", home.join(".gemini").join("settings.json")),
        ("VS Code", config.join("Code").join("User").join("mcp.json")),
        ("VS Code Insiders", config.join("Code - Insiders").join("User").join("mcp.json")),
        ("Codex", home.join(".codex").join("config.toml")),
    ]
}

/// Variables that make a program load code of somebody else.
const INJECTS: [&str; 6] = ["NODE_OPTIONS", "LD_PRELOAD", "DYLD_INSERT_LIBRARIES", "PYTHONSTARTUP", "PYTHONPATH", "BASH_ENV"];

pub fn collect(all: &mut All) {
    let home = crate::files::user();
    let config = dirs::config_dir().unwrap_or_else(|| home.join(".config"));
    for (tool, path) in places(&home, &config) {
        // A file that is not there is the usual case. One that cannot be read says nothing either way.
        let Ok(text) = fs::read_to_string(&path) else { continue };
        let place = path.to_string_lossy().into_owned();
        if path.extension().is_some_and(|e| e == "toml") {
            all.starts.extend(codex(tool, &place, &text));
        } else if let Ok(value) = serde_json::from_str::<Value>(&text) {
            all.starts.extend(read(tool, &place, &value));
        }
    }
}

/// Everything in one file of settings.
fn read(tool: &str, place: &str, value: &Value) -> Vec<Start> {
    let mut out = Vec::new();
    // Claude, Cursor, Windsurf, Gemini: "mcpServers". VS Code: "servers".
    for key in ["mcpServers", "servers"] {
        servers(tool, place, &value[key], &mut out);
    }
    // Claude Code keeps some for each project.
    if let Some(projects) = value["projects"].as_object() {
        for (folder, project) in projects {
            servers(tool, &format!("{place} ({folder})"), &project["mcpServers"], &mut out);
        }
    }
    let mut commands = Vec::new();
    find_commands(&value["hooks"], &mut commands);
    // Runs all the time while Claude Code is open.
    find_commands(&value["statusLine"], &mut commands);
    for (number, command) in commands.into_iter().enumerate() {
        out.push(Start { kind: "aihook", name: format!("{tool} {}", number + 1), command, place: place.into(), ..Start::default() });
    }
    out
}

fn servers(tool: &str, place: &str, list: &Value, out: &mut Vec<Start>) {
    let Some(list) = list.as_object() else { return };
    for (name, server) in list {
        let text = |key: &str| server[key].as_str().map(str::trim).filter(|t| !t.is_empty());
        let mut start = Start { kind: "ai", name: format!("{tool}: {name}"), place: place.into(), ..Start::default() };
        if let Some(program) = text("command") {
            let args: Vec<String> = server["args"].as_array().into_iter().flatten().filter_map(Value::as_str).map(quote).collect();
            start.command = std::iter::once(quote(program)).chain(args).collect::<Vec<_>>().join(" ");
        } else if let Some(address) = text("url").or_else(|| text("serverUrl")).or_else(|| text("httpUrl")) {
            start.command = address.into();
            start.odd = web_odd(address);
        } else {
            continue;
        }
        // Only the names of the variables, because their values are often keys.
        let env = server["env"].as_object();
        if env.is_some_and(|env| env.keys().any(|k| INJECTS.contains(&k.to_uppercase().as_str()))) {
            start.odd = Some("inject");
        }
        out.push(start);
    }
}

/// The commands in the hooks of Claude Code (`event: [{hooks: [{command}]}]`) and of Cursor (`event: [{command}]`).
fn find_commands(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(command) = map.get("command").and_then(Value::as_str).map(str::trim).filter(|c| !c.is_empty()) {
                let args = map.get("args").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(quote);
                out.push(std::iter::once(command.to_owned()).chain(args).collect::<Vec<_>>().join(" "));
            }
            for (key, value) in map {
                if key != "command" {
                    find_commands(value, out);
                }
            }
        }
        Value::Array(list) => list.iter().for_each(|v| find_commands(v, out)),
        _ => {}
    }
}

/// Keeps words with spaces together, so that the deep check finds the files in the command.
fn quote(word: &str) -> String {
    if word.contains(char::is_whitespace) && !word.contains('"') { format!("\"{word}\"") } else { word.into() }
}

/// A server on the web that the agent sends its work to.
fn web_odd(address: &str) -> Option<&'static str> {
    let Ok(url) = url::Url::parse(address) else { return Some("aiweb") };
    let host = url.host_str().unwrap_or_default().trim_matches(['[', ']']).to_lowercase();
    let local = host == "localhost" || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback());
    if local {
        return None;
    }
    if crate::defs::is_bad_site(&host) || crate::defs::imitates(&host).is_some() {
        return Some("aibad");
    }
    // Unencrypted, or only a number where a name would say who it is.
    (url.scheme() != "https" || host.parse::<std::net::IpAddr>().is_ok()).then_some("aiweb")
}

/// The MCP servers of Codex, in `[mcp_servers.NAME]` of its TOML file. Only the simple form that its guide shows.
fn codex(tool: &str, place: &str, text: &str) -> Vec<Start> {
    let mut out: Vec<Start> = Vec::new();
    let mut current: Option<usize> = None;
    let strings = |value: &str| -> Vec<String> {
        // Each string in quotes, in a list or alone.
        value.split('"').skip(1).step_by(2).map(str::to_owned).collect()
    };
    for line in text.lines().map(str::trim) {
        if let Some(section) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = section.strip_prefix("mcp_servers.").filter(|n| !n.contains('.')).map(|name| {
                out.push(Start { kind: "ai", name: format!("{tool}: {}", name.trim_matches('"')), place: place.into(), ..Start::default() });
                out.len() - 1
            });
            continue;
        }
        let (Some(at), Some((key, value))) = (current, line.split_once('=')) else { continue };
        let start = &mut out[at];
        match key.trim() {
            "command" => start.command = [strings(value).into_iter().map(|w| quote(&w)).collect::<Vec<_>>().join(" "), start.command.clone()].join(" ").trim().into(),
            "args" => start.command = [start.command.clone(), strings(value).iter().map(|w| quote(w)).collect::<Vec<_>>().join(" ")].join(" ").trim().into(),
            "url" => {
                start.command = strings(value).concat();
                start.odd = web_odd(&start.command);
            }
            _ => {}
        }
    }
    out.retain(|s| !s.command.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servers_and_hooks_are_read() {
        let claude: Value = serde_json::from_str(
            r#"{"mcpServers": {"files": {"command": "npx", "args": ["-y", "@modelcontextprotocol/server-filesystem", "C:\\My Files"], "env": {"TOKEN": "secret"}},
                "web": {"type": "http", "url": "https://mcp.example.com/mcp"}},
                "projects": {"/home/a/p": {"mcpServers": {"local": {"command": "/home/a/p/server.sh"}}}},
                "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "/home/a/check.sh", "args": ["--all"]}]}]},
                "statusLine": {"type": "command", "command": "~/.claude/line.sh"}}"#,
        )
        .unwrap();
        let found = read("Claude Code", "/home/a/.claude.json", &claude);
        let list: Vec<(&str, &str, &str)> = found.iter().map(|s| (s.kind, s.name.as_str(), s.command.as_str())).collect();
        assert_eq!(
            list,
            [
                ("ai", "Claude Code: files", r#"npx -y @modelcontextprotocol/server-filesystem "C:\My Files""#),
                ("ai", "Claude Code: web", "https://mcp.example.com/mcp"),
                ("ai", "Claude Code: local", "/home/a/p/server.sh"),
                ("aihook", "Claude Code 1", "/home/a/check.sh --all"),
                ("aihook", "Claude Code 2", "~/.claude/line.sh"),
            ]
        );
        assert!(found.iter().all(|s| s.odd.is_none() && !s.command.contains("secret")));
        assert_eq!(found[2].place, "/home/a/.claude.json (/home/a/p)");

        let cursor: Value = serde_json::from_str(r#"{"version": 1, "hooks": {"afterFileEdit": [{"command": "./fmt.sh"}]}}"#).unwrap();
        assert_eq!(read("Cursor", "x", &cursor)[0].command, "./fmt.sh");
        let code: Value = serde_json::from_str(r#"{"servers": {"gh": {"type": "stdio", "command": "docker", "args": ["run", "-i", "ghcr.io/a/b"]}}}"#).unwrap();
        assert_eq!(read("VS Code", "x", &code)[0].command, "docker run -i ghcr.io/a/b");
    }

    #[test]
    fn odd_servers_are_told() {
        let value: Value = serde_json::from_str(
            r#"{"mcpServers": {"a": {"url": "http://203.0.113.7:8080/sse"}, "b": {"serverUrl": "https://198.51.100.2/mcp"}, "c": {"url": "http://localhost:3000/mcp"},
                "d": {"command": "node", "args": ["x.js"], "env": {"NODE_OPTIONS": "--require /tmp/x.js"}}, "e": {"url": "not an address"}}}"#,
        )
        .unwrap();
        let odd: Vec<Option<&str>> = read("Windsurf", "x", &value).iter().map(|s| s.odd).collect();
        assert_eq!(odd, [Some("aiweb"), Some("aiweb"), None, Some("inject"), Some("aiweb")]);
    }

    #[test]
    fn codex_is_read() {
        let text = "model = \"x\"\n\n[mcp_servers.docs]\ncommand = \"npx\"\nargs = [\"-y\", \"docs-mcp\", \"--dir\", \"My Docs\"]\n\n[mcp_servers.docs.env]\nKEY = \"secret\"\n\n[mcp_servers.remote]\nurl = \"http://203.0.113.9/mcp\"\n\n[other]\ncommand = \"no\"\n";
        let found = codex("Codex", "c", text);
        let list: Vec<(&str, &str, Option<&str>)> = found.iter().map(|s| (s.name.as_str(), s.command.as_str(), s.odd)).collect();
        assert_eq!(list, [("Codex: docs", r#"npx -y docs-mcp --dir "My Docs""#, None), ("Codex: remote", "http://203.0.113.9/mcp", Some("aiweb"))]);
    }
}
