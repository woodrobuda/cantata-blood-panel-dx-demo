// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! Text and Markdown reports. Every report starts and ends with the notice.

use serde_json::Value;

use crate::fmtutil::{py_fixed, py_g};
use crate::{NON_AFFILIATION, NOTICE_FULL};

fn mark(status: &str) -> &'static str {
    match status {
        "below range" => "v",
        "within range" => " ",
        "above range" => "^",
        _ => " ",
    }
}

fn criteria(m: &Value, snap: &Value) -> Vec<String> {
    let mut rows = Vec::new();
    for (title, key) in [
        ("required", "required"),
        ("any of", "any_of"),
        ("supporting", "supporting"),
    ] {
        if let Some(arr) = m.get(key).and_then(|x| x.as_array()) {
            for c in arr {
                if c.get("met") == Some(&Value::Null) {
                    rows.push(format!(
                        "      [{title}] {} -> not measured",
                        c.get("criterion").and_then(|x| x.as_str()).unwrap_or("")
                    ));
                    continue;
                }
                let code = c.get("code").and_then(|x| x.as_str()).unwrap_or("");
                let meta = snap
                    .get("analytes")
                    .and_then(|a| a.get(code))
                    .cloned()
                    .unwrap_or(Value::Null);
                let decimals = meta.get("decimals").and_then(|x| x.as_u64()).unwrap_or(1) as usize;
                let unit = meta.get("unit").and_then(|x| x.as_str()).unwrap_or("");
                let value = c.get("value").and_then(|x| x.as_f64()).unwrap_or(0.0);
                let low = c.get("low").and_then(|x| x.as_f64()).unwrap_or(0.0);
                let high = c.get("high").and_then(|x| x.as_f64()).unwrap_or(0.0);
                let met = c.get("met") == Some(&Value::Bool(true));
                let val = format!(
                    "{} {unit} (range {}-{})",
                    py_fixed(value, decimals),
                    py_g(low),
                    py_g(high)
                );
                rows.push(format!(
                    "      [{title}] {} -> {val}: {}",
                    c.get("criterion").and_then(|x| x.as_str()).unwrap_or(""),
                    if met { "met" } else { "not met" }
                ));
            }
        }
    }
    rows
}

pub fn format_text(snap: &Value, patient: Option<&str>, visit: Option<&str>) -> String {
    let mut out = vec![
        NOTICE_FULL.to_string(),
        NON_AFFILIATION.to_string(),
        String::new(),
    ];
    if let Some(patients) = snap.get("patients").and_then(|x| x.as_object()) {
        for (pid, recs) in patients {
            if patient.is_some_and(|p| p != pid) {
                continue;
            }
            if let Some(arr) = recs.as_array() {
                for r in arr {
                    let date = r.get("date").and_then(|x| x.as_str()).unwrap_or("");
                    if visit.is_some_and(|v| v != date) {
                        continue;
                    }
                    let sex = r.get("sex").and_then(|x| x.as_str()).unwrap_or("");
                    let age = r.get("age").and_then(|x| x.as_i64()).unwrap_or(0);
                    let counts = r.get("counts").cloned().unwrap_or(Value::Null);
                    let below = counts
                        .get("below range")
                        .and_then(|x| x.as_i64())
                        .unwrap_or(0);
                    let within = counts
                        .get("within range")
                        .and_then(|x| x.as_i64())
                        .unwrap_or(0);
                    let above = counts
                        .get("above range")
                        .and_then(|x| x.as_i64())
                        .unwrap_or(0);
                    out.push(format!(
                        "== {pid} (synthetic, {sex}, age {age}), visit {date}: {below} below, {within} within, {above} above range =="
                    ));
                    if let Some(flags) = r.get("flags").and_then(|x| x.as_object()) {
                        for (code, a) in flags {
                            let status = a.get("status").and_then(|x| x.as_str()).unwrap_or("");
                            if status != "within range" {
                                let meta = snap
                                    .get("analytes")
                                    .and_then(|m| m.get(code))
                                    .cloned()
                                    .unwrap_or(Value::Null);
                                let name = meta.get("name").and_then(|x| x.as_str()).unwrap_or("");
                                let unit = meta.get("unit").and_then(|x| x.as_str()).unwrap_or("");
                                let decimals =
                                    meta.get("decimals").and_then(|x| x.as_u64()).unwrap_or(1)
                                        as usize;
                                let value = a.get("value").and_then(|x| x.as_f64()).unwrap_or(0.0);
                                let low = a.get("low").and_then(|x| x.as_f64()).unwrap_or(0.0);
                                let high = a.get("high").and_then(|x| x.as_f64()).unwrap_or(0.0);
                                out.push(format!(
                                    "  {} {:<36} {:>8} {:<14} [{}-{}] {status}",
                                    mark(status),
                                    name,
                                    py_fixed(value, decimals),
                                    unit,
                                    py_g(low),
                                    py_g(high)
                                ));
                            }
                        }
                    }
                    let matches = r.get("matches").and_then(|x| x.as_array());
                    if matches.map(|m| m.is_empty()).unwrap_or(true) {
                        out.push(
                            "  No candidate patterns matched the rule table (this says nothing about health)."
                                .into(),
                        );
                    }
                    if let Some(ms) = matches {
                        for m in ms {
                            let met = m
                                .get("supporting_met")
                                .and_then(|x| x.as_u64())
                                .unwrap_or(0);
                            let tot = m
                                .get("supporting_total")
                                .and_then(|x| x.as_u64())
                                .unwrap_or(0);
                            out.push(format!(
                                "  * {}",
                                m.get("wording").and_then(|x| x.as_str()).unwrap_or("")
                            ));
                            let mut rule_line = format!(
                                "      rule {} ({})",
                                m.get("rule_id").and_then(|x| x.as_str()).unwrap_or(""),
                                m.get("family").and_then(|x| x.as_str()).unwrap_or("")
                            );
                            if tot > 0 {
                                rule_line.push_str(&format!(
                                    "; supporting criteria present: {met} of {tot}"
                                ));
                            }
                            out.push(rule_line);
                            out.extend(criteria(m, snap));
                            if let Some(nm) = m.get("not_measured").and_then(|x| x.as_array()) {
                                if !nm.is_empty() {
                                    let joined = nm
                                        .iter()
                                        .filter_map(|x| x.as_str())
                                        .collect::<Vec<_>>()
                                        .join(", ");
                                    out.push(format!("      not measured in this panel: {joined}"));
                                }
                            }
                            out.push(format!(
                                "      limitations: {}",
                                m.get("limitations").and_then(|x| x.as_str()).unwrap_or("")
                            ));
                            let refs = m
                                .get("refs")
                                .and_then(|x| x.as_array())
                                .map(|a| {
                                    a.iter()
                                        .filter_map(|x| x.as_str())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                })
                                .unwrap_or_default();
                            out.push(format!("      sources: {refs}"));
                        }
                    }
                    out.push(String::new());
                }
            }
        }
    }
    out.push(NOTICE_FULL.to_string());
    out.join("\n")
}

pub fn format_markdown(snap: &Value, patient: Option<&str>, visit: Option<&str>) -> String {
    let mut out = vec![
        format!("> **{NOTICE_FULL}**"),
        String::new(),
        format!("*{NON_AFFILIATION}*"),
        String::new(),
    ];
    if let Some(patients) = snap.get("patients").and_then(|x| x.as_object()) {
        for (pid, recs) in patients {
            if patient.is_some_and(|p| p != pid) {
                continue;
            }
            if let Some(arr) = recs.as_array() {
                for r in arr {
                    let date = r.get("date").and_then(|x| x.as_str()).unwrap_or("");
                    if visit.is_some_and(|v| v != date) {
                        continue;
                    }
                    let sex = r.get("sex").and_then(|x| x.as_str()).unwrap_or("");
                    let age = r.get("age").and_then(|x| x.as_i64()).unwrap_or(0);
                    out.push(format!(
                        "## {pid} (synthetic; {sex}, age {age}) - visit {date}"
                    ));
                    out.push(String::new());
                    out.push("| Analyte | Value | Reference range | Status |".into());
                    out.push("|---|---|---|---|".into());
                    if let Some(flags) = r.get("flags").and_then(|x| x.as_object()) {
                        for (code, a) in flags {
                            let meta = snap
                                .get("analytes")
                                .and_then(|m| m.get(code))
                                .cloned()
                                .unwrap_or(Value::Null);
                            let name = meta.get("name").and_then(|x| x.as_str()).unwrap_or("");
                            let unit = meta.get("unit").and_then(|x| x.as_str()).unwrap_or("");
                            let decimals =
                                meta.get("decimals").and_then(|x| x.as_u64()).unwrap_or(1) as usize;
                            let value = a.get("value").and_then(|x| x.as_f64()).unwrap_or(0.0);
                            let low = a.get("low").and_then(|x| x.as_f64()).unwrap_or(0.0);
                            let high = a.get("high").and_then(|x| x.as_f64()).unwrap_or(0.0);
                            let status = a.get("status").and_then(|x| x.as_str()).unwrap_or("");
                            out.push(format!(
                                "| {name} | {} {unit} | {}-{} | {status} |",
                                py_fixed(value, decimals),
                                py_g(low),
                                py_g(high)
                            ));
                        }
                    }
                    out.push(String::new());
                    out.push("### Candidate patterns".into());
                    out.push(String::new());
                    let matches = r.get("matches").and_then(|x| x.as_array());
                    if matches.map(|m| m.is_empty()).unwrap_or(true) {
                        out.push(
                            "No candidate patterns matched the rule table (this says nothing about health)."
                                .into(),
                        );
                    }
                    if let Some(ms) = matches {
                        for m in ms {
                            out.push(format!(
                                "**{}**",
                                m.get("wording").and_then(|x| x.as_str()).unwrap_or("")
                            ));
                            out.push(String::new());
                            let tot = m
                                .get("supporting_total")
                                .and_then(|x| x.as_u64())
                                .unwrap_or(0);
                            let met = m
                                .get("supporting_met")
                                .and_then(|x| x.as_u64())
                                .unwrap_or(0);
                            let mut line = format!(
                                "* Rule `{}` ({})",
                                m.get("rule_id").and_then(|x| x.as_str()).unwrap_or(""),
                                m.get("family").and_then(|x| x.as_str()).unwrap_or("")
                            );
                            if tot > 0 {
                                line.push_str(&format!(
                                    "; supporting criteria present: {met} of {tot}"
                                ));
                            }
                            out.push(line);
                            for row in criteria(m, snap) {
                                out.push(format!("* {}", row.trim()));
                            }
                            out.push(format!(
                                "* Limitations: {}",
                                m.get("limitations").and_then(|x| x.as_str()).unwrap_or("")
                            ));
                            let refs = m
                                .get("refs")
                                .and_then(|x| x.as_array())
                                .map(|a| {
                                    a.iter()
                                        .filter_map(|x| x.as_str())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                })
                                .unwrap_or_default();
                            out.push(format!("* Sources: {refs}"));
                            out.push(String::new());
                        }
                    }
                    out.push(String::new());
                }
            }
        }
    }
    out.push("---".into());
    out.push(format!("**{NOTICE_FULL}**"));
    out.push(String::new());
    out.join("\n")
}
