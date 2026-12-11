//! Builds the hook snippets you paste into Claude Code and Antigravity so they
//! tell the pets when they start and stop working. We never edit those config
//! files ourselves; the app copies the text and you decide where it goes.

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

/// What a hook has to print back. Antigravity wants a reply on stdout; for
/// Stop it needs an explicit decision or it may keep the agent going.
pub fn hook_reply(tool: crate::activity::Tool, event: &str) -> Option<&'static str> {
    match tool {
        crate::activity::Tool::Claude => None,
        crate::activity::Tool::Antigravity => {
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
        let s = claude_settings(r"C:\Program Files\Desktop Pets\desktop-pets.exe");
        assert!(balanced(&s));
        assert!(s.contains("\"C:/Program Files/Desktop Pets/desktop-pets.exe\""));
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
    fn escaping() {
        assert_eq!(json_str("a\"b\\c"), r#""a\"b\\c""#);
    }
}
