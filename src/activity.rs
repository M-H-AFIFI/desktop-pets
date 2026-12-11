//! Keeps track of what Claude Code and Antigravity are doing, based on the
//! hook events they send us. Each tool can have several sessions open at once
//! (two terminals, two editor windows), so state is kept per session and then
//! folded into one answer per tool.

use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum ToolState {
    Idle,
    /// Just finished a turn. Shown as a short celebration.
    Done,
    Busy,
    /// Stopped and waiting on you, usually for a permission prompt.
    Waiting,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Tool {
    Claude,
    Antigravity,
}

impl Tool {
    pub const ALL: [Tool; 2] = [Tool::Claude, Tool::Antigravity];

    pub fn key(self) -> &'static str {
        match self {
            Tool::Claude => "claude",
            Tool::Antigravity => "antigravity",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Tool::Claude => "Claude Code",
            Tool::Antigravity => "Antigravity",
        }
    }

    pub fn from_key(s: &str) -> Option<Tool> {
        match s.to_ascii_lowercase().as_str() {
            "claude" | "claude-code" | "claudecode" => Some(Tool::Claude),
            "antigravity" | "gravity" | "agy" => Some(Tool::Antigravity),
            _ => None,
        }
    }
}

/// How long "done" stays on screen.
pub const DONE_SECS: f64 = 3.0;
/// A session that said "busy" and then went quiet (crashed, killed terminal)
/// should not keep the pet typing forever.
pub const BUSY_TIMEOUT_SECS: f64 = 10.0 * 60.0;
/// Same idea for a forgotten permission prompt.
pub const WAITING_TIMEOUT_SECS: f64 = 30.0 * 60.0;

/// What a single hook event means for the session that sent it.
pub fn event_state(tool: Tool, event: &str, payload: &str) -> Option<ToolState> {
    let e = event.to_ascii_lowercase();
    let state = match tool {
        Tool::Claude => match e.as_str() {
            "userpromptsubmit" | "pretooluse" | "posttooluse" | "posttoolusefailure" | "subagentstart" => ToolState::Busy,
            "permissionrequest" => ToolState::Waiting,
            // Notification covers several things; only the permission prompt needs you.
            "notification" => {
                if payload.contains("permission_prompt") {
                    ToolState::Waiting
                } else {
                    return None;
                }
            }
            "stop" => ToolState::Done,
            "stopfailure" | "interrupt" | "sessionend" | "sessionstart" => ToolState::Idle,
            _ => return None,
        },
        Tool::Antigravity => match e.as_str() {
            "preinvocation" | "pretooluse" | "posttooluse" => ToolState::Busy,
            "stop" => ToolState::Done,
            "sessionstart" | "sessionend" => ToolState::Idle,
            _ => return None,
        },
    };
    Some(state)
}

#[derive(Default)]
pub struct Activity {
    // (tool, session id) -> (state, time it was set)
    sessions: HashMap<(Tool, String), (ToolState, f64)>,
}

impl Activity {
    pub fn set(&mut self, tool: Tool, session: &str, state: ToolState, now: f64) {
        let key = (tool, session.to_string());
        if state == ToolState::Idle {
            self.sessions.remove(&key);
        } else {
            self.sessions.insert(key, (state, now));
        }
    }

    pub fn state(&self, tool: Tool, now: f64) -> ToolState {
        self.sessions
            .iter()
            .filter(|((t, _), _)| *t == tool)
            .map(|(_, &(s, since))| effective(s, now - since))
            .max()
            .unwrap_or(ToolState::Idle)
    }

    /// Drops sessions that have timed out so the map does not grow forever.
    pub fn prune(&mut self, now: f64) {
        self.sessions.retain(|_, &mut (s, since)| effective(s, now - since) != ToolState::Idle);
    }
}

fn effective(state: ToolState, age: f64) -> ToolState {
    let limit = match state {
        ToolState::Done => DONE_SECS,
        ToolState::Busy => BUSY_TIMEOUT_SECS,
        ToolState::Waiting => WAITING_TIMEOUT_SECS,
        ToolState::Idle => 0.0,
    };
    if age < limit {
        state
    } else {
        ToolState::Idle
    }
}

/// Pulls a string field out of a JSON hook payload without a JSON parser.
/// Good enough for ids, which never contain quotes or escapes.
pub fn json_field<'a>(json: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("\"{name}\"");
    let at = json.find(&key)? + key.len();
    let rest = json[at..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(&rest[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_events() {
        let c = Tool::Claude;
        assert_eq!(event_state(c, "UserPromptSubmit", ""), Some(ToolState::Busy));
        assert_eq!(event_state(c, "PreToolUse", ""), Some(ToolState::Busy));
        assert_eq!(event_state(c, "PermissionRequest", ""), Some(ToolState::Waiting));
        assert_eq!(event_state(c, "Stop", ""), Some(ToolState::Done));
        assert_eq!(event_state(c, "SessionEnd", ""), Some(ToolState::Idle));
        let n = r#"{"hook_event_name":"Notification","notification_type":"permission_prompt"}"#;
        assert_eq!(event_state(c, "Notification", n), Some(ToolState::Waiting));
        let n = r#"{"notification_type":"idle_prompt"}"#;
        assert_eq!(event_state(c, "Notification", n), None);
        assert_eq!(event_state(c, "SomethingNew", ""), None);
    }

    #[test]
    fn antigravity_events() {
        let a = Tool::Antigravity;
        assert_eq!(event_state(a, "PreInvocation", ""), Some(ToolState::Busy));
        assert_eq!(event_state(a, "PostToolUse", ""), Some(ToolState::Busy));
        assert_eq!(event_state(a, "Stop", ""), Some(ToolState::Done));
    }

    #[test]
    fn sessions_fold_together() {
        let mut a = Activity::default();
        let c = Tool::Claude;
        a.set(c, "one", ToolState::Busy, 0.0);
        a.set(c, "two", ToolState::Done, 0.0);
        assert_eq!(a.state(c, 1.0), ToolState::Busy);
        a.set(c, "two", ToolState::Waiting, 1.0);
        assert_eq!(a.state(c, 1.5), ToolState::Waiting);
        a.set(c, "two", ToolState::Idle, 2.0);
        a.set(c, "one", ToolState::Done, 2.0);
        assert_eq!(a.state(c, 3.0), ToolState::Done);
        assert_eq!(a.state(c, 2.0 + DONE_SECS + 0.1), ToolState::Idle);
        assert_eq!(a.state(Tool::Antigravity, 3.0), ToolState::Idle);
    }

    #[test]
    fn stale_busy_times_out() {
        let mut a = Activity::default();
        a.set(Tool::Claude, "s", ToolState::Busy, 0.0);
        assert_eq!(a.state(Tool::Claude, BUSY_TIMEOUT_SECS - 1.0), ToolState::Busy);
        assert_eq!(a.state(Tool::Claude, BUSY_TIMEOUT_SECS + 1.0), ToolState::Idle);
        a.prune(BUSY_TIMEOUT_SECS + 1.0);
        assert!(a.sessions.is_empty());
    }

    #[test]
    fn json_fields() {
        let j = r#"{"session_id": "abc-123", "cwd":"C:\\x"}"#;
        assert_eq!(json_field(j, "session_id"), Some("abc-123"));
        assert_eq!(json_field(j, "missing"), None);
        assert_eq!(json_field(r#"{"conversationId":"c9"}"#, "conversationId"), Some("c9"));
    }
}
