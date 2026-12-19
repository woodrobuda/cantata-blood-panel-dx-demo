// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! Advisory features for the educational blood-panel demo.
//! Each one returns a proposal a person must approve. With AI disabled, these
//! functions return [`AiError::Disabled`] and do not call a model.
//!
//! NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. Synthetic data only.

#![forbid(unsafe_code)]

use std::sync::Arc;

use ai_access::backend::ChatBackend;
use ai_access::chat::run_chat;
use ai_access::config::AiConfig;
use ai_access::error::AiError;
use ai_access::proposal::Proposal;
use ai_access::tools::{Tool, ToolRegistry};
use blood_panel_dx::analytes::{analyte, MAX_VALUE, MEASURED};
use blood_panel_dx::panels::load_panels;
use blood_panel_dx::report::{format_markdown, format_text};
use blood_panel_dx::rules::{rule_by_id, rules};
use blood_panel_dx::runtime::Pipeline;
use blood_panel_dx::{NON_AFFILIATION, NOTICE_FULL};
use serde_json::{json, Value};

pub const SYSTEM_PROMPT: &str = "\
You answer questions about an educational, rule-based synthetic blood-panel demo. \
NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. \
Do not use for any clinical decision. Consult a licensed clinician. \
This software is not FDA-cleared or FDA-approved and is not a medical device. \
You are advisory and read-only. You never diagnose, never give treatment advice, never write files, and never change anything. \
A human approves every draft. Use only the facts JSON. Quote rule text when explaining a fired rule. \
Keep the wording 'not medical advice' and 'not a diagnostic device'. If you are unsure, say so.";

fn sample_snapshot() -> Result<Value, AiError> {
    let visits = load_panels("sample").map_err(ai_access::msg_err)?;
    let mut pipe = Pipeline::new().map_err(ai_access::msg_err)?;
    pipe.run(&visits).map_err(ai_access::msg_err)?;
    Ok(pipe.snapshot())
}

pub fn list_panels() -> Value {
    match sample_snapshot() {
        Ok(snap) => {
            let mut rows = Vec::new();
            if let Some(patients) = snap.get("patients").and_then(|x| x.as_object()) {
                for (pid, recs) in patients {
                    if let Some(arr) = recs.as_array() {
                        for r in arr {
                            rows.push(json!({
                                "patient": pid,
                                "date": r.get("date"),
                                "sex": r.get("sex"),
                                "age": r.get("age"),
                            }));
                        }
                    }
                }
            }
            json!({"panels": rows, "synthetic": true, "notice": NOTICE_FULL})
        }
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn get_panel(patient: &str, visit: Option<&str>) -> Value {
    match sample_snapshot() {
        Ok(snap) => {
            let recs = snap
                .get("patients")
                .and_then(|p| p.get(patient))
                .cloned()
                .unwrap_or(Value::Null);
            json!({
                "patient": patient,
                "visit": visit,
                "records": recs,
                "notice": NOTICE_FULL,
                "synthetic": true,
            })
        }
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn list_rules() -> Value {
    let rows: Vec<Value> = rules()
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "family": r.family,
                "label": r.label,
                "wording": format!("Pattern consistent with {}. Consider discussing these results with a licensed clinician.", r.label),
                "required": r.required.iter().map(|c| c.text()).collect::<Vec<_>>(),
                "any_of": r.any_of.iter().map(|c| c.text()).collect::<Vec<_>>(),
                "supporting": r.supporting.iter().map(|c| c.text()).collect::<Vec<_>>(),
                "suppressed_by": r.suppressed_by,
                "limitations": r.limitations,
                "refs": r.refs,
            })
        })
        .collect();
    json!({"rules": rows, "notice": NOTICE_FULL})
}

pub fn fired_rules(patient: &str, visit: Option<&str>) -> Value {
    match sample_snapshot() {
        Ok(snap) => {
            let mut fired = Vec::new();
            if let Some(arr) = snap
                .get("patients")
                .and_then(|p| p.get(patient))
                .and_then(|x| x.as_array())
            {
                for r in arr {
                    let date = r.get("date").and_then(|x| x.as_str()).unwrap_or("");
                    if visit.is_some_and(|v| v != date) {
                        continue;
                    }
                    fired.push(json!({
                        "date": date,
                        "matches": r.get("matches"),
                    }));
                }
            }
            json!({"patient": patient, "fired": fired, "notice": NOTICE_FULL})
        }
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn get_report(patient: &str, format: &str) -> Value {
    match sample_snapshot() {
        Ok(snap) => {
            let body = if format == "markdown" {
                format_markdown(&snap, Some(patient), None)
            } else {
                format_text(&snap, Some(patient), None)
            };
            json!({"patient": patient, "format": format, "report": body, "notice": NOTICE_FULL})
        }
        Err(e) => json!({"error": e.to_string()}),
    }
}

pub fn rule_trace(patient: &str, visit: Option<&str>) -> Value {
    let fired = fired_rules(patient, visit);
    let mut explanations = Vec::new();
    if let Some(visits) = fired.get("fired").and_then(|x| x.as_array()) {
        for v in visits {
            if let Some(matches) = v.get("matches").and_then(|x| x.as_array()) {
                for m in matches {
                    let id = m.get("rule_id").and_then(|x| x.as_str()).unwrap_or("");
                    let rule = rule_by_id(id);
                    explanations.push(json!({
                        "rule_id": id,
                        "quoted_rule_text": rule.map(|r| format!(
                            "{} | required: {} | any of: {} | supporting: {} | limitations: {}",
                            r.label,
                            r.required.iter().map(|c| c.text()).collect::<Vec<_>>().join("; "),
                            r.any_of.iter().map(|c| c.text()).collect::<Vec<_>>().join(" or "),
                            r.supporting.iter().map(|c| c.text()).collect::<Vec<_>>().join("; "),
                            r.limitations
                        )),
                        "wording": m.get("wording"),
                        "required": m.get("required"),
                        "any_of": m.get("any_of"),
                        "supporting": m.get("supporting"),
                        "why": "A rule fires when every required criterion holds and, if any-of is present, at least one any-of criterion holds. Supporting criteria never block a rule.",
                    }));
                }
            }
        }
    }
    json!({
        "patient": patient,
        "explanations": explanations,
        "notice": NOTICE_FULL,
        "non_affiliation": NON_AFFILIATION,
    })
}

pub fn report_summary_facts(patient: &str) -> Value {
    let report = get_report(patient, "text");
    json!({
        "patient": patient,
        "report": report.get("report"),
        "notice": NOTICE_FULL,
        "educator_note": "This is a teaching summary of synthetic data. NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE.",
    })
}

pub fn consistency_hints(csv: &str) -> Value {
    let mut hints = Vec::new();
    match load_panels(csv) {
        Err(e) => {
            hints.push(format!("The file did not load: {e}"));
        }
        Ok(visits) => {
            for v in visits {
                for code in MEASURED {
                    if !v.values.contains_key(*code) {
                        hints.push(format!(
                            "{} visit {}: missing synthetic value {code}",
                            v.patient, v.date
                        ));
                    }
                }
                for (code, val) in &v.values {
                    if let Some(a) = analyte(code) {
                        let (lo, hi) = a.range_for(&v.sex);
                        if *val < 0.0 || *val > MAX_VALUE {
                            hints.push(format!(
                                "{} visit {}: {code} is outside the accepted numeric bounds",
                                v.patient, v.date
                            ));
                        } else if *val < lo || *val > hi {
                            hints.push(format!(
                                "{} visit {}: {code} {val} is outside the illustrative range {lo}-{hi} (hint only)",
                                v.patient, v.date
                            ));
                        }
                    }
                }
            }
        }
    }
    json!({
        "hints": hints,
        "blocking": false,
        "notice": NOTICE_FULL,
        "note": "Hints only. A run is not started or blocked by this list.",
    })
}

pub fn registry() -> ToolRegistry {
    let mut reg = ToolRegistry::default();
    let _ = reg.register(Tool::read_only(
        "list_panels",
        "List synthetic panels. Read-only.",
        json!({"type": "object", "properties": {}}),
        |_| Ok(list_panels()),
    ));
    let _ = reg.register(Tool::read_only(
        "get_panel",
        "Read one synthetic panel. Read-only.",
        json!({"type": "object", "properties": {"patient": {"type": "string"}, "visit": {"type": "string"}}, "required": ["patient"]}),
        |args| {
            let p = args.get("patient").and_then(|v| v.as_str()).unwrap_or("");
            let visit = args.get("visit").and_then(|v| v.as_str());
            Ok(get_panel(p, visit))
        },
    ));
    let _ = reg.register(Tool::read_only(
        "list_rules",
        "Read the rule definitions. Read-only.",
        json!({"type": "object", "properties": {}}),
        |_| Ok(list_rules()),
    ));
    let _ = reg.register(Tool::read_only(
        "fired_rules",
        "Read which rules fired for a synthetic panel. Read-only.",
        json!({"type": "object", "properties": {"patient": {"type": "string"}, "visit": {"type": "string"}}, "required": ["patient"]}),
        |args| {
            let p = args.get("patient").and_then(|v| v.as_str()).unwrap_or("");
            let visit = args.get("visit").and_then(|v| v.as_str());
            Ok(fired_rules(p, visit))
        },
    ));
    let _ = reg.register(Tool::read_only(
        "get_report",
        "Read a text or markdown report for a synthetic patient. Read-only.",
        json!({"type": "object", "properties": {"patient": {"type": "string"}, "format": {"type": "string"}}, "required": ["patient"]}),
        |args| {
            let p = args.get("patient").and_then(|v| v.as_str()).unwrap_or("");
            let format = args.get("format").and_then(|v| v.as_str()).unwrap_or("text");
            Ok(get_report(p, format))
        },
    ));
    let _ = reg.register(Tool::read_only(
        "rule_trace",
        "Explain which rules fired and quote the rule text. Read-only.",
        json!({"type": "object", "properties": {"patient": {"type": "string"}, "visit": {"type": "string"}}, "required": ["patient"]}),
        |args| {
            let p = args.get("patient").and_then(|v| v.as_str()).unwrap_or("");
            let visit = args.get("visit").and_then(|v| v.as_str());
            Ok(rule_trace(p, visit))
        },
    ));
    let _ = reg.register(Tool::read_only(
        "consistency_hints",
        "Flag missing or out-of-range synthetic values before a run. Hints only.",
        json!({"type": "object", "properties": {"csv": {"type": "string"}}}),
        |args| {
            let csv = args.get("csv").and_then(|v| v.as_str()).unwrap_or("sample");
            Ok(consistency_hints(csv))
        },
    ));
    reg
}

fn draft(
    cfg: &AiConfig,
    backend: &dyn ChatBackend,
    kind: &str,
    facts: Value,
) -> Result<Proposal, AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    let user = format!(
        "Write a short answer for a person. Use only these facts:\n{facts}\n\
         Keep NOT MEDICAL ADVICE and NOT A DIAGNOSTIC DEVICE. Do not diagnose or suggest treatment."
    );
    let reg = registry();
    let turn = run_chat(
        backend,
        &reg,
        &cfg.model,
        SYSTEM_PROMPT,
        &user,
        facts,
        kind,
        None,
        &cfg.secrets(),
    )?;
    let mut proposal = turn.proposal;
    proposal.applied = false;
    proposal.requires_human_approval = true;
    Ok(proposal)
}

pub fn advise_trace(
    cfg: &AiConfig,
    patient: &str,
    visit: Option<&str>,
    backend: &dyn ChatBackend,
) -> Result<Proposal, AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    draft(cfg, backend, "rule_trace", rule_trace(patient, visit))
}

pub fn advise_summary(
    cfg: &AiConfig,
    patient: &str,
    backend: &dyn ChatBackend,
) -> Result<Proposal, AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    draft(
        cfg,
        backend,
        "report_summary",
        report_summary_facts(patient),
    )
}

pub fn advise_hints(
    cfg: &AiConfig,
    csv: &str,
    backend: &dyn ChatBackend,
) -> Result<Proposal, AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    draft(cfg, backend, "consistency_hints", consistency_hints(csv))
}

pub fn load_config() -> Result<AiConfig, AiError> {
    AiConfig::from_env()
}

fn live(cfg: &AiConfig) -> Result<ai_access::backend::OpenAiCompatible, AiError> {
    ai_access::backend::OpenAiCompatible::new(
        cfg.base_url.clone(),
        cfg.api_key().map(|s| s.to_string()),
        cfg.allow_remote,
    )
}

pub fn proposal_json(p: &Proposal) -> String {
    serde_json::to_string(p).unwrap_or_else(|_| "{}".into())
}

pub fn trace_live(cfg: &AiConfig, patient: &str, visit: Option<&str>) -> Result<String, AiError> {
    let backend = live(cfg)?;
    Ok(proposal_json(&advise_trace(cfg, patient, visit, &backend)?))
}

pub fn summary_live(
    cfg: &AiConfig,
    patient: &str,
    _visit: Option<&str>,
) -> Result<String, AiError> {
    let backend = live(cfg)?;
    Ok(proposal_json(&advise_summary(cfg, patient, &backend)?))
}

pub fn hints_live(cfg: &AiConfig, csv: &str) -> Result<String, AiError> {
    let backend = live(cfg)?;
    Ok(proposal_json(&advise_hints(cfg, csv, &backend)?))
}

pub fn mcp_stdio(cfg: &AiConfig) -> Result<(), AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    ai_access::mcp::stdio_loop(&registry())
}

pub fn serve(cfg: &AiConfig) -> Result<(), AiError> {
    if !cfg.enabled {
        return Err(AiError::Disabled);
    }
    cfg.validate()?;
    let token = cfg
        .http_token()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            ai_access::msg_err("refusing to listen without BLOOD_PANEL_DX_AI_HTTP_TOKEN")
        })?
        .to_string();
    let backend = Arc::new(ai_access::backend::OpenAiCompatible::new(
        cfg.base_url.clone(),
        cfg.api_key().map(|s| s.to_string()),
        cfg.allow_remote,
    )?);
    let state = Arc::new(ai_access::server::AppState {
        registry: registry(),
        token_hash: ai_access::server::token_hash(&token),
        backend,
        model: cfg.model.clone(),
        system: SYSTEM_PROMPT.into(),
        audit: ai_access::audit::AuditLog::new(&cfg.audit_path, cfg.secrets()),
        secrets: cfg.secrets(),
    });
    let rt = tokio::runtime::Runtime::new().map_err(|e| ai_access::msg_err(e.to_string()))?;
    rt.block_on(ai_access::server::serve(cfg, state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ai_access::backend::MockBackend;

    fn enabled() -> AiConfig {
        let mut cfg = AiConfig::disabled();
        cfg.enabled = true;
        cfg.base_url = "http://127.0.0.1:9/v1".into();
        cfg.model = "mock".into();
        cfg.http_bind = "127.0.0.1:9".into();
        cfg
    }

    #[test]
    fn mock_features_quote_rules_and_keep_notice() {
        let cfg = enabled();
        let backend = MockBackend::new(
            "Draft for an educator. NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. A person reviews it.",
        );
        let trace = advise_trace(&cfg, "SYNTH-IDA", None, &backend).unwrap();
        assert!(trace.requires_human_approval);
        assert!(!trace.applied);
        let blob = trace.facts.to_string();
        assert!(blob.contains("R-ANEM-IDA"));
        assert!(blob.contains("Hemoglobin below range"));
        assert!(blob.contains("NOT MEDICAL ADVICE"));
        let summary = advise_summary(&cfg, "SYNTH-IDA", &backend).unwrap();
        assert!(summary
            .facts
            .to_string()
            .contains("NOT A DIAGNOSTIC DEVICE"));
        assert!(summary.draft.contains("NOT MEDICAL ADVICE"));
        let hints = advise_hints(&cfg, "sample", &backend).unwrap();
        assert_eq!(hints.facts["blocking"], false);
        let off = AiConfig::disabled();
        assert!(matches!(
            advise_trace(&off, "SYNTH-IDA", None, &backend).unwrap_err(),
            AiError::Disabled
        ));
    }

    #[test]
    fn mcp_tools_are_read_only() {
        let reg = registry();
        let listed = reg.list();
        assert!(listed.iter().all(|t| t["read_only"] == true));
        let names: Vec<_> = listed
            .iter()
            .filter_map(|t| t["name"].as_str().map(|s| s.to_string()))
            .collect();
        for need in [
            "list_panels",
            "get_panel",
            "list_rules",
            "fired_rules",
            "get_report",
        ] {
            assert!(names.iter().any(|n| n == need), "{need}");
        }
        let v = reg
            .call("fired_rules", json!({"patient": "SYNTH-IDA"}))
            .unwrap();
        assert!(v.to_string().contains("R-ANEM-IDA"));
    }
}
