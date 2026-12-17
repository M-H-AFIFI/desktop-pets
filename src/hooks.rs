//! Builds the hook snippets you paste into each coding tool so it tells the
//! pets when it starts and stops working. We never edit those config files
//! ourselves; the app copies the text and you decide where it goes.

use crate::activity::Tool;

/// Claude Code events we listen to, and the matcher each one needs (if any).
pub const CLAUDE_EVENTS: [(&str, Option<&str>); 9] = [
    ("UserPromptSubmit", None),
    ("PreToolUse", Some("*")),
    ("PostToolUse", Some("*")),
    ("PermissionRequest", Some("*")),
    ("Notification", Some("permission_prompt")),
    ("Stop", None),
    ("StopFailure", None),
    ("Interrupt", None),
    ("SessionEnd", None),
];

pub fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Forward slashes work everywhere on Windows and spare everyone from
/// doubled backslashes in JSON.
pub fn slashes(path: &str) -> String {
    path.replace('\\', "/")
}

/// The `hooks` block for `~/.claude/settings.json`.
///
/// Uses the exec form (`command` plus `args`), so no shell is involved and
/// spaces in the path are fine. `async` keeps Claude Code from waiting on us.
pub fn claude_settings(exe: &str) -> String {
    let exe = json_str(&slashes(exe));
    let mut out = String::from("{\n  \"hooks\": {\n");
    for (i, (event, matcher)) in CLAUDE_EVENTS.iter().enumerate() {
        let matcher = match matcher {
            Some(m) => format!("\"matcher\": {}, ", json_str(m)),
            None => String::new(),
        };
        out.push_str(&format!(
            "    \"{event}\": [\n      {{ {matcher}\"hooks\": [{{ \"type\": \"command\", \"command\": {exe}, \"args\": [\"hook\", \"claude\", \"{event}\"], \"async\": true }}] }}\n    ]{}\n",
            if i + 1 < CLAUDE_EVENTS.len() { "," } else { "" }
        ));
    }
    out.push_str("  }\n}\n");
    out
}

/// A complete `hooks.json` for Antigravity, either `~/.gemini/config/hooks.json`
/// for every workspace or `.agents/hooks.json` for one.
///
/// Antigravity takes a single command line, so `exe` should already be a path
/// without spaces (the app passes the short 8.3 form when it needs to).
pub fn antigravity_hooks(exe: &str) -> String {
    let cmd = |event: &str| json_str(&format!("{} hook antigravity {event}", slashes(exe)));
    format!(
        "{{\n  \"desktop-pets\": {{\n    \"enabled\": true,\n    \
         \"PreInvocation\": [\n      {{ \"type\": \"command\", \"command\": {}, \"timeout\": 5 }}\n    ],\n    \
         \"PostToolUse\": [\n      {{ \"matcher\": \".*\", \"hooks\": [{{ \"type\": \"command\", \"command\": {}, \"timeout\": 5 }}] }}\n    ],\n    \
         \"Stop\": [\n      {{ \"type\": \"command\", \"command\": {}, \"timeout\": 5 }}\n    ]\n  }}\n}}\n",
        cmd("PreInvocation"),
        cmd("PostToolUse"),
        cmd("Stop"),
    )
}

/// Codex events we listen to. Interrupt hooks may take at most 3 seconds.
pub const CODEX_EVENTS: [&str; 7] =
    ["UserPromptSubmit", "PreToolUse", "PostToolUse", "PermissionRequest", "Stop", "Interrupt", "SessionEnd"];

/// A complete `hooks.json` for Codex, `~/.codex/hooks.json`. Codex runs each
/// hook as one command line, so `exe` should be a path without spaces, as for
/// Antigravity. New hooks only run once you trust them in Codex's `/hooks`.
pub fn codex_hooks(exe: &str) -> String {
    let mut out = String::from("{\n  \"hooks\": {\n");
    for (i, event) in CODEX_EVENTS.iter().enumerate() {
        let cmd = json_str(&format!("{} hook codex {event}", slashes(exe)));
        let timeout = if *event == "Interrupt" { 3 } else { 5 };
        out.push_str(&format!(
            "    \"{event}\": [\n      {{ \"hooks\": [{{ \"type\": \"command\", \"command\": {cmd}, \"async\": true, \"timeout\": {timeout} }}] }}\n    ]{}\n",
            if i + 1 < CODEX_EVENTS.len() { "," } else { "" }
        ));
    }
    out.push_str("  }\n}\n");
    out
}

/// A small OpenCode plugin, saved as
/// `~/.config/opencode/plugins/desktop-pets.js`. OpenCode has no command
/// hooks, so the plugin listens to its events and starts us with the event
/// name, the same way the other tools do. One file works with OpenCode 2
/// (`setup`) and with OpenCode 1.18.29 and newer (`server`).
pub fn opencode_plugin(exe: &str) -> String {
    let exe = json_str(&slashes(exe));
    format!(
        r#"// Taskbar Companions: tells your coding buddy what OpenCode is up to.
// Save this file as ~/.config/opencode/plugins/desktop-pets.js
import {{ spawn }} from "node:child_process"

const EXE = {exe}

function tell(event, session) {{
  try {{
    const child = spawn(EXE, ["hook", "opencode", event], {{ stdio: ["pipe", "ignore", "ignore"], windowsHide: true }})
    child.on("error", () => {{}})
    child.stdin.on("error", () => {{}})
    child.stdin.end(JSON.stringify({{ session_id: session || "default" }}))
    child.unref()
  }} catch {{}}
}}

function onEvent(event) {{
  const p = (event && event.properties) || {{}}
  const session = p.sessionID || (p.info && p.info.id)
  switch (event && event.type) {{
    case "session.status":
      if (p.status && p.status.type !== "idle") tell("session.busy", session)
      break
    case "session.idle":
    case "session.error":
    case "session.deleted":
    case "permission.asked":
    case "permission.replied":
      tell(event.type, session)
      break
  }}
}}

export default {{
  id: "desktop-pets",
  // OpenCode 2
  setup(ctx) {{
    const stop = new AbortController()
    ;(async () => {{
      try {{
        for await (const event of ctx.event.subscribe({{ signal: stop.signal }})) onEvent(event)
      }} catch {{}}
    }})()
    return () => stop.abort()
  }},
  // OpenCode 1
  async server() {{
    return {{ event: async ({{ event }}) => onEvent(event) }}
  }},
}}
"#
    )
}

/// Hermes Agent events we listen to.
pub const HERMES_EVENTS: [&str; 6] =
    ["pre_llm_call", "pre_tool_call", "post_tool_call", "pre_approval_request", "post_llm_call", "on_session_end"];

/// The `hooks:` block for `~/.hermes/config.yaml`. Hermes splits the command
/// like a shell would without running one, so `exe` should be a path without
/// spaces. Hermes asks once before it runs each new hook.
pub fn hermes_hooks(exe: &str) -> String {
    let mut out = String::from("hooks:\n");
    for event in HERMES_EVENTS {
        // a JSON string is also a valid YAML double-quoted string
        let cmd = json_str(&format!("{} hook hermes {event}", slashes(exe)));
        out.push_str(&format!("  {event}:\n    - command: {cmd}\n      timeout: 5\n"));
    }
    out
}

/// The setup text for one tool. `short` is the same path in the short form
/// without spaces, for the tools that take a single command line.
pub fn setup(tool: Tool, exe: &str, short: &str) -> String {
    match tool {
        Tool::Claude => claude_settings(exe),
        Tool::Codex => codex_hooks(short),
        Tool::Antigravity => antigravity_hooks(short),
        Tool::OpenCode => opencode_plugin(exe),
        Tool::Hermes => hermes_hooks(short),
    }
}

/// Where the setup text goes, short enough for one line in Settings.
pub fn setup_hint(tool: Tool) -> &'static str {
    match tool {
        Tool::Claude => "Add to ~/.claude/settings.json",
        Tool::Codex => "Add to ~/.codex/hooks.json, then trust it in /hooks",
        Tool::Antigravity => "Save as ~/.gemini/config/hooks.json",
        Tool::OpenCode => "Save in ~/.config/opencode/plugins/",
        Tool::Hermes => "Add to ~/.hermes/config.yaml, approve once",
    }
}

/// What a hook has to print back. Antigravity wants a reply on stdout; for
/// Stop it needs an explicit decision or it may keep the agent going. Hermes
/// reads stdout as JSON and warns about anything else.
pub fn hook_reply(tool: Tool, event: &str) -> Option<&'static str> {
    match tool {
        Tool::Claude | Tool::Codex | Tool::OpenCode => None,
        Tool::Hermes => Some("{}"),
        Tool::Antigravity => {
            if event.eq_ignore_ascii_case("stop") {
                Some("{\"decision\":\"stop\"}")
            } else {
                Some("{}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Minimal check that braces and brackets pair up outside strings.
    fn balanced(s: &str) -> bool {
        let mut stack = Vec::new();
        let mut in_str = false;
        let mut esc = false;
        for c in s.chars() {
            if in_str {
                match (esc, c) {
                    (true, _) => esc = false,
                    (false, '\\') => esc = true,
                    (false, '"') => in_str = false,
                    _ => {}
                }
                continue;
            }
            match c {
                '"' => in_str = true,
                '{' | '[' => stack.push(c),
                '}' | ']' => {
                    let open = if c == '}' { '{' } else { '[' };
                    if stack.pop() != Some(open) {
                        return false;
                    }
                }
                _ => {}
            }
        }
        stack.is_empty() && !in_str
    }

    #[test]
    fn claude_snippet() {
        let s = claude_settings(r"C:\Program Files\Taskbar Companions\desktop-pets.exe");
        assert!(balanced(&s));
        assert!(s.contains("\"C:/Program Files/Taskbar Companions/desktop-pets.exe\""));
        for (event, _) in CLAUDE_EVENTS {
            assert!(s.contains(&format!("[\"hook\", \"claude\", \"{event}\"]")));
        }
        assert!(!s.contains(",\n  }"), "no trailing comma");
    }

    #[test]
    fn antigravity_snippet() {
        let s = antigravity_hooks(r"C:\Users\me\DESKTO~1\desktop-pets.exe");
        assert!(balanced(&s));
        assert!(s.contains("C:/Users/me/DESKTO~1/desktop-pets.exe hook antigravity Stop"));
    }

    #[test]
    fn codex_snippet() {
        let s = codex_hooks(r"C:\Users\me\DESKTO~1\desktop-pets.exe");
        assert!(balanced(&s));
        for event in CODEX_EVENTS {
            assert!(s.contains(&format!("\"C:/Users/me/DESKTO~1/desktop-pets.exe hook codex {event}\"")));
        }
        assert!(!s.contains(",\n  }"), "no trailing comma");
    }

    #[test]
    fn opencode_snippet() {
        let s = opencode_plugin(r"C:\Program Files\Taskbar Companions\desktop-pets.exe");
        assert!(balanced(&s));
        assert!(s.contains("const EXE = \"C:/Program Files/Taskbar Companions/desktop-pets.exe\""));
        assert!(s.contains("export default {"));
        // every event the plugin sends has to mean something to us
        for event in ["session.busy", "session.idle", "session.error", "session.deleted", "permission.asked", "permission.replied"] {
            assert!(crate::activity::event_state(Tool::OpenCode, event, "").is_some(), "{event}");
        }
    }

    #[test]
    fn hermes_snippet() {
        let s = hermes_hooks(r"C:\Users\me\DESKTO~1\desktop-pets.exe");
        assert!(s.starts_with("hooks:\n"));
        for event in HERMES_EVENTS {
            assert!(s.contains(&format!("  {event}:\n    - command: \"C:/Users/me/DESKTO~1/desktop-pets.exe hook hermes {event}\"\n")));
            assert!(crate::activity::event_state(Tool::Hermes, event, "").is_some(), "{event}");
        }
    }

    #[test]
    fn codex_events_are_known() {
        for event in CODEX_EVENTS {
            assert!(crate::activity::event_state(Tool::Codex, event, "").is_some(), "{event}");
        }
    }

    #[test]
    fn escaping() {
        assert_eq!(json_str("a\"b\\c"), r#""a\"b\\c""#);
    }
}
