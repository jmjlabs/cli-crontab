use chrono::{DateTime, Utc};
use wasm_bindgen::prelude::*;

use crate::parse_cron;

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Parses a 5-field cron expression or `@` macro and computes upcoming UTC runs from `now_ms`.
#[wasm_bindgen]
pub fn inspect_cron(expr: &str, count: usize, now_ms: f64) -> String {
    let sched = match parse_cron(expr) {
        Ok(s) => s,
        Err(e) => {
            return format!("{{\"ok\":false,\"error\":\"{}\"}}", escape_json(&e));
        }
    };
    let from: DateTime<Utc> = DateTime::from_timestamp_millis(now_ms as i64).unwrap_or_default();
    let runs = sched.next_runs(from, count.clamp(1, 25));
    let runs_json = runs
        .iter()
        .map(|dt| format!("\"{}\"", dt.format("%Y-%m-%d %H:%M UTC")))
        .collect::<Vec<_>>()
        .join(",");
    let desc = sched.describe();
    format!(
        "{{\"ok\":true,\"description\":\"{}\",\"runs\":[{}]}}",
        escape_json(&desc),
        runs_json
    )
}
