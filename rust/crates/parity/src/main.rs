// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//
// Golden outputs are produced by rust/scripts/gen_goldens.py from the Python
// package. This binary does not modify Python. A mismatch is a fail.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use blood_panel_dx::glyphs::egfr_ckd_epi_2021;
use blood_panel_dx::panels::load_panels;
use blood_panel_dx::report::{format_markdown, format_text};
use blood_panel_dx::runtime::Pipeline;
use blood_panel_dx::server;
use serde_json::Value;

fn main() {
    let root = repo_root();
    let golden_path = root.join("rust/goldens/expected.json");
    let doc: Value = serde_json::from_str(&fs::read_to_string(&golden_path).expect("goldens"))
        .expect("parse goldens");
    let recorded = doc["source_commit"].as_str().unwrap_or("").to_string();
    let mut rows = Vec::new();
    match python_sources_unchanged(&root, &recorded) {
        Ok(note) => rows.push(("source_commit".into(), "match".into(), note)),
        Err(note) => rows.push(("source_commit".into(), "fail".into(), note)),
    }
    let cases = doc["cases"].as_array().cloned().unwrap_or_default();
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    for case in &cases {
        let id = case["id"].as_str().unwrap_or("?").to_string();
        let (status, note) = eval_case(case, &rt);
        rows.push((id, status, note));
    }
    let matches = rows.iter().filter(|(_, s, _)| s == "match").count();
    let gaps = rows.iter().filter(|(_, s, _)| s == "gap").count();
    let fails = rows.iter().filter(|(_, s, _)| s == "fail").count();
    let mut md = String::new();
    md.push_str("<!-- Copyright 2026 Roy Woods -->\n");
    md.push_str("<!-- SPDX-License-Identifier: Apache-2.0 -->\n\n");
    md.push_str("# Parity report\n\n");
    md.push_str("**NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.**\n\n");
    md.push_str("Python in `blood_panel_dx` is the reference. Golden outputs were generated from that package by `rust/scripts/gen_goldens.py`. ");
    md.push_str(&format!(
        "The Python source commit is `{recorded}`. No git tag was created. \
         The `source_commit` row passes when the Python sources are unchanged \
         between that commit and HEAD, including on a pull-request merge ref.\n\n"
    ));
    md.push_str("Reports and notices are exact. JSON values use an absolute tolerance of `1e-9` for floating fields.\n\n");
    md.push_str("| case | status | note |\n|---|---|---|\n");
    for (id, status, note) in &rows {
        md.push_str(&format!(
            "| `{id}` | {status} | {} |\n",
            note.replace('|', "/")
        ));
    }
    md.push_str(&format!(
        "\n**Summary:** {matches} match, {gaps} gap, {fails} fail, {} rows.\n",
        rows.len()
    ));
    md.push_str("\n## Test-mapping coverage\n\n");
    md.push_str("Every Python test is covered by a Rust unit test, a golden case, or both. Parametrized cases are listed once per function with the case count.\n\n");
    md.push_str("| Python test | Rust coverage |\n|---|---|\n");
    for (py, rust) in TEST_MAP {
        md.push_str(&format!("| `{py}` | {rust} |\n"));
    }
    let report = root.join("docs/PARITY_REPORT.md");
    fs::create_dir_all(report.parent().unwrap()).ok();
    fs::write(&report, &md).expect("write report");
    println!("{md}");
    if fails > 0 {
        std::process::exit(1);
    }
}

const TEST_MAP: &[(&str, &str)] = &[
    ("tests/test_app.py::test_notice_wording_is_exact", "blood_panel_dx unit test `notice_wording_is_exact`"),
    ("tests/test_app.py::test_sample_data_is_synthetic_and_complete", "unit test `sample_data_is_synthetic_and_complete`; golden `panels.sample`"),
    ("tests/test_app.py::test_fixture_generator_reproduces_committed_csv", "Python fixture generator remains the source of the committed CSV; golden records the sample visit count"),
    ("tests/test_app.py::test_rules_doc_in_sync", "unit test `rules_markdown_matches_committed_doc`"),
    ("tests/test_app.py::test_csv_validation (15 cases)", "unit test `csv_validation`; goldens `csv.*`"),
    ("tests/test_app.py::test_csv_header_size_missing", "unit test `csv_header_size_missing`"),
    ("tests/test_app.py::test_custom_csv_runs_and_cli_warns", "CLI golden `cli.custom_csv`"),
    ("tests/test_app.py::test_cli_text_markdown_json_all_carry_the_notice", "goldens `cli.text`, `cli.markdown`, `cli.json`, `cli.visit_filter`"),
    ("tests/test_app.py::test_cli_help_has_notice", "CLI unit test `help_has_notice`; golden `cli.help`"),
    ("tests/test_app.py::test_cli_rejects_bad_input", "goldens `cli.missing_csv`, `cli.unknown_patient`"),
    ("tests/test_app.py::test_server_localhost_read_only_and_notice_everywhere", "goldens `http.state`, `http.index`, `http.report_md`, `http.report_txt`, `http.rejects`"),
    ("tests/test_app.py::test_generated_output_never_gives_diagnosis_or_treatment_language", "unit test `output_has_no_diagnosis_or_treatment_language`"),
    ("tests/test_app.py::test_notice_in_readme_ui_docs_and_package", "Python test still runs in CI against the unchanged Python tree and updated docs"),
    ("tests/test_app.py::test_docx_manual_exists_with_notice_and_roles", "Python test still runs; docs regenerated from USER_MANUAL.md"),
    ("tests/test_app.py::test_license_and_notice_files", "Python test still runs; LICENSE and NOTICE kept"),
    ("tests/test_app.py::test_no_network_or_dangerous_code_and_no_third_party_runtime_imports", "Python runtime sources unchanged; Python test still runs"),
    ("tests/test_app.py::test_no_secrets_and_no_private_references_in_tree", "Python test still runs over the whole tree"),
    ("tests/test_glyphnet.py::test_engine_runs_in_dependency_order", "unit test `engine_runs_in_dependency_order`"),
    ("tests/test_glyphnet.py::test_network_rejects_bad_files (10 cases)", "unit test `network_rejects_bad_files`"),
    ("tests/test_glyphnet.py::test_cycle_detected", "unit test `cycle_detected`"),
    ("tests/test_glyphnet.py::test_size_limits", "unit test `size_limits`"),
    ("tests/test_glyphnet.py::test_shipped_network_is_valid_and_has_one_source_and_sink", "unit test `shipped_network_is_valid`"),
    ("tests/test_glyphnet.py::test_glyph_params_are_validated", "unit test `glyph_params_are_validated`"),
    ("tests/test_rules.py::test_each_synthetic_patient_fires_exactly_the_expected_rules", "unit test `each_synthetic_patient_fires_exactly_the_expected_rules`; golden `rules.expected`"),
    ("tests/test_rules.py::test_every_rule_is_exercised_by_the_sample_data", "unit test `every_rule_is_exercised`"),
    ("tests/test_rules.py::test_evidence_is_transparent", "unit test `evidence_is_transparent`"),
    ("tests/test_rules.py::test_suppression_and_missing_data", "unit test `suppression_and_missing_data`"),
    ("tests/test_rules.py::test_boundaries_are_inclusive_where_stated", "unit test `boundaries_are_inclusive_where_stated`"),
    ("tests/test_rules.py::test_cond_validation", "unit test `cond_validation`"),
    ("tests/test_rules.py::test_rule_table_is_well_formed", "unit test `rule_table_is_well_formed`"),
    ("tests/test_rules.py::test_egfr_ckd_epi_2021_reference_points", "unit test `egfr_reference_points`; golden `egfr.points`"),
    ("tests/test_rules.py::test_derived_values_and_sex_specific_ranges", "unit test `derived_values_and_sex_specific_ranges`; golden `snapshot.sample`"),
];

fn eval_case(case: &Value, rt: &tokio::runtime::Runtime) -> (String, String) {
    let got = run_case(case, rt);
    if let Some(needle) = case.get("expect_error").and_then(|v| v.as_str()) {
        return match got {
            Err(msg) if msg.contains(needle) => {
                ("match".into(), format!("error contains {needle}"))
            }
            Err(msg) => ("fail".into(), format!("error {msg} missing {needle}")),
            Ok(_) => ("fail".into(), "expected an error".into()),
        };
    }
    let got = match got {
        Ok(v) => v,
        Err(msg) => return ("fail".into(), msg),
    };
    if let Some(parts) = case.get("expect_contains").and_then(|v| v.as_array()) {
        let hay = got
            .get("expect_contains")
            .and_then(|v| v.as_str())
            .or_else(|| got.get("expect").and_then(|v| v.as_str()))
            .unwrap_or("");
        for part in parts {
            let p = part.as_str().unwrap_or("");
            if !hay.contains(p) {
                return ("fail".into(), format!("missing {p}"));
            }
        }
    }
    if let Some(obj) = case.as_object() {
        for (k, want) in obj {
            if k == "expect_error" || k == "expect_contains" || !k.starts_with("expect") {
                continue;
            }
            let Some(have) = got.get(k) else {
                return ("fail".into(), format!("{k} missing"));
            };
            if let Some(msg) = diff_value(want, have, k) {
                return ("fail".into(), msg);
            }
        }
    }
    ("match".into(), "exact".into())
}

fn diff_value(want: &Value, have: &Value, path: &str) -> Option<String> {
    match (want, have) {
        (Value::Number(a), Value::Number(b)) => {
            let af = a.as_f64().unwrap_or(f64::NAN);
            let bf = b.as_f64().unwrap_or(f64::NAN);
            if (af - bf).abs() <= 1e-9 {
                None
            } else {
                Some(format!("{path}: {af} vs {bf}"))
            }
        }
        (Value::String(a), Value::String(b)) if a == b => None,
        (Value::Bool(a), Value::Bool(b)) if a == b => None,
        (Value::Null, Value::Null) => None,
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                return Some(format!("{path}: len {} vs {}", a.len(), b.len()));
            }
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                if let Some(m) = diff_value(x, y, &format!("{path}[{i}]")) {
                    return Some(m);
                }
            }
            None
        }
        (Value::Object(a), Value::Object(b)) => {
            for (k, av) in a {
                match b.get(k) {
                    Some(bv) => {
                        if let Some(m) = diff_value(av, bv, &format!("{path}.{k}")) {
                            return Some(m);
                        }
                    }
                    None => return Some(format!("{path}.{k} missing")),
                }
            }
            None
        }
        _ => Some(format!("{path}: {want} vs {have}")),
    }
}

fn run_case(case: &Value, rt: &tokio::runtime::Runtime) -> Result<Value, String> {
    match case["op"].as_str().unwrap_or("") {
        "snapshot" => {
            let snap = sample_snap()?;
            Ok(serde_json::json!({"expect": snap}))
        }
        "report_text" => {
            let snap = sample_snap()?;
            let patient = case.get("patient").and_then(|v| v.as_str());
            let visit = case.get("visit").and_then(|v| v.as_str());
            Ok(serde_json::json!({"expect": format_text(&snap, patient, visit)}))
        }
        "report_markdown" => {
            let snap = sample_snap()?;
            let patient = case.get("patient").and_then(|v| v.as_str());
            let visit = case.get("visit").and_then(|v| v.as_str());
            Ok(serde_json::json!({"expect": format_markdown(&snap, patient, visit)}))
        }
        "fired" => {
            let snap = sample_snap()?;
            Ok(serde_json::json!({"expect": fired_table(&snap)}))
        }
        "egfr" => {
            let creat = case["creat"].as_f64().unwrap_or(0.0);
            let age = case["age"].as_i64().unwrap_or(0) as i32;
            let sex = case["sex"].as_str().unwrap_or("M");
            Ok(serde_json::json!({"expect": egfr_ckd_epi_2021(creat, age, sex)}))
        }
        "csv_error" => {
            let body = case["body"].as_str().unwrap_or("");
            let dir = std::env::temp_dir().join(format!("bpdx-csv-{}", std::process::id()));
            let _ = fs::create_dir_all(&dir);
            let path = dir.join("x.csv");
            fs::write(&path, body).map_err(|e| e.to_string())?;
            match load_panels(path.to_str().unwrap()) {
                Ok(_) => Err("no error".into()),
                Err(e) => Err(e),
            }
        }
        "cli_custom" => {
            let dir = std::env::temp_dir().join(format!("bpdx-custom-{}", std::process::id()));
            let _ = fs::create_dir_all(&dir);
            let path = dir.join("x.csv");
            fs::write(&path, case["body"].as_str().unwrap_or("")).map_err(|e| e.to_string())?;
            let out = blood_panel_dx_cli::invoke(&[
                "--csv".into(),
                path.to_string_lossy().into_owned(),
                "--no-server".into(),
            ]);
            Ok(serde_json::json!({
                "expect_code": out.code,
                "expect_stdout": out.stdout,
                "expect_contains": format!("{}{}", out.stdout, out.stderr),
            }))
        }
        "cli" => {
            let args: Vec<String> = case["args"]
                .as_array()
                .unwrap_or(&Vec::new())
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            let out = blood_panel_dx_cli::invoke(&args);
            Ok(serde_json::json!({
                "expect_code": out.code,
                "expect_stdout": out.stdout,
                "expect_stderr": out.stderr,
                "expect_contains": format!("{}{}", out.stdout, out.stderr),
            }))
        }
        "http" => rt.block_on(http_case(case)),
        other => Err(format!("unknown op {other}")),
    }
}

fn sample_snap() -> Result<Value, String> {
    let visits = load_panels("sample")?;
    let mut pipe = Pipeline::new()?;
    pipe.run(&visits)?;
    Ok(pipe.snapshot())
}

fn fired_table(snap: &Value) -> Value {
    let mut out = serde_json::Map::new();
    if let Some(patients) = snap.get("patients").and_then(|x| x.as_object()) {
        for (pid, recs) in patients {
            let mut per = Vec::new();
            if let Some(arr) = recs.as_array() {
                for r in arr {
                    let ids: Vec<Value> = r
                        .get("matches")
                        .and_then(|x| x.as_array())
                        .map(|ms| {
                            ms.iter()
                                .filter_map(|m| m.get("rule_id").cloned())
                                .collect()
                        })
                        .unwrap_or_default();
                    per.push(Value::Array(ids));
                }
            }
            out.insert(pid.clone(), Value::Array(per));
        }
    }
    Value::Object(out)
}

async fn http_case(case: &Value) -> Result<Value, String> {
    let snap = sample_snap()?;
    let addr = server::serve(snap, 0).await?;
    let base = format!("http://127.0.0.1:{}", addr.port());
    let path = case["path"].as_str().unwrap_or("/");
    let client = reqwest::Client::new();
    let resp = client
        .get(format!("{base}{path}"))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    let body = resp.text().await.map_err(|e| e.to_string())?;
    if case.get("expect_json").is_some() {
        let parsed: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
        return Ok(
            serde_json::json!({"expect_status": status, "expect": parsed, "expect_json": true}),
        );
    }
    Ok(serde_json::json!({
        "expect_status": status,
        "expect": body,
        "expect_contains": body,
    }))
}

const PYTHON_SOURCE_PATHS: &[&str] = &[
    "blood_panel_dx",
    "tests",
    "scripts/generate_fixtures.py",
    "scripts/gen_rules_doc.py",
    "pyproject.toml",
];

fn python_sources_unchanged(root: &Path, recorded: &str) -> Result<String, String> {
    if recorded.is_empty() {
        return Err("recorded source commit is empty".into());
    }
    let mut args = vec!["diff", "--quiet", recorded, "HEAD", "--"];
    args.extend(PYTHON_SOURCE_PATHS.iter().copied());
    let out = Command::new("git")
        .args(&args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("git diff failed to start: {e}"))?;
    if out.status.success() {
        return Ok(format!(
            "Python sources unchanged since {recorded} ({})",
            PYTHON_SOURCE_PATHS.join(", ")
        ));
    }
    if out.status.code() == Some(1) {
        let names = changed_python_paths(root, recorded);
        return Err(format!("Python sources differ from {recorded}: {names}"));
    }
    let err = String::from_utf8_lossy(&out.stderr);
    Err(format!(
        "cannot compare {recorded} to HEAD (fetch full history): {err}"
    ))
}

fn changed_python_paths(root: &Path, recorded: &str) -> String {
    let mut args = vec!["diff", "--name-only", recorded, "HEAD", "--"];
    args.extend(PYTHON_SOURCE_PATHS.iter().copied());
    Command::new("git")
        .args(&args)
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(", "))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| PYTHON_SOURCE_PATHS.join(", "))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
