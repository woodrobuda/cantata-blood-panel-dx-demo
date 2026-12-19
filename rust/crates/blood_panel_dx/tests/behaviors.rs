// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! Behaviors checked by the Python test suite.

use std::collections::HashMap;
use std::fs;
use std::io::Write;

use blood_panel_dx::analytes::{analyte, analytes};
use blood_panel_dx::fmtutil::py_g;
use blood_panel_dx::glyphnet::{parse_network, Glyph, Network, Param, Registry};
use blood_panel_dx::glyphs::{egfr_ckd_epi_2021, glyphs};
use blood_panel_dx::panels::load_panels;
use blood_panel_dx::report::{format_markdown, format_text};
use blood_panel_dx::rules::{evaluate, match_rules, rules, rules_markdown, Cond};
use blood_panel_dx::runtime::{Pipeline, NETWORK_TEXT};
use blood_panel_dx::{NON_AFFILIATION, NOTICE, NOTICE_FULL};
use serde_json::{json, Value};

const EXACT: &str = "NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician.";

fn snap() -> Value {
    let mut p = Pipeline::new().unwrap();
    p.run(&load_panels("sample").unwrap()).unwrap();
    p.snapshot()
}

#[test]
fn notice_wording_is_exact() {
    assert_eq!(NOTICE, EXACT);
    assert!(NOTICE_FULL.starts_with(EXACT));
    assert!(NOTICE_FULL.contains("not FDA-cleared"));
    assert!(NON_AFFILIATION.contains("Khoros"));
    assert!(NON_AFFILIATION.contains("Khoral Research"));
}

#[test]
fn sample_data_is_synthetic_and_complete() {
    let v = load_panels("sample").unwrap();
    assert_eq!(v.len(), 17);
    assert!(v.iter().all(|x| x.patient.starts_with("SYNTH-")));
}

#[test]
fn rules_markdown_matches_committed_doc() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let doc = fs::read_to_string(root.join("docs/RULES.md")).unwrap();
    assert_eq!(doc, rules_markdown());
}

#[test]
fn csv_validation() {
    let bodies = [
        "bad id!,40,F,2025-01-01,HGB,13\n",
        "P1,40,X,2025-01-01,HGB,13\n",
        "P1,abc,F,2025-01-01,HGB,13\n",
        "P1,12,F,2025-01-01,HGB,13\n",
        "P1,130,F,2025-01-01,HGB,13\n",
        "P1,40,F,01/01/2025,HGB,13\n",
        "P1,40,F,2025-01-01,XYZ,13\n",
        "P1,40,F,2025-01-01,TSAT,13\n",
        "P1,40,F,2025-01-01,EGFR,90\n",
        "P1,40,F,2025-01-01,HGB,abc\n",
        "P1,40,F,2025-01-01,HGB,nan\n",
        "P1,40,F,2025-01-01,HGB,-1\n",
        "P1,40,F,2025-01-01,HGB,13\nP1,40,F,2025-01-01,HGB,14\n",
        "P1,40,F,2025-01-01,HGB,13\nP1,41,F,2025-02-01,HGB,14\n",
        "",
    ];
    let dir = std::env::temp_dir().join(format!("bpdx-val-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    for (i, body) in bodies.iter().enumerate() {
        let path = dir.join(format!("{i}.csv"));
        fs::write(
            &path,
            format!("patient_id,age,sex,visit_date,analyte,value\n{body}"),
        )
        .unwrap();
        assert!(load_panels(path.to_str().unwrap()).is_err(), "{body}");
    }
}

#[test]
fn csv_header_size_missing() {
    let dir = std::env::temp_dir().join(format!("bpdx-hdr-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("x.csv");
    fs::write(&path, "a,b\n1,2\n").unwrap();
    assert!(load_panels(path.to_str().unwrap()).is_err());
    let mut f = fs::File::create(&path).unwrap();
    write!(
        f,
        "patient_id,age,sex,visit_date,analyte,value\nP1,40,F,2025-01-01,HGB,13\n{}",
        "#".repeat(1_000_001)
    )
    .unwrap();
    assert!(load_panels(path.to_str().unwrap()).is_err());
    assert!(load_panels(dir.join("missing.csv").to_str().unwrap()).is_err());
}

#[test]
fn each_synthetic_patient_fires_exactly_the_expected_rules() {
    let snap = snap();
    let expect: &[(&str, &[&[&str]])] = &[
        ("SYNTH-NORMAL", &[&[]]),
        ("SYNTH-IDA", &[&["R-ANEM-IDA"]]),
        ("SYNTH-MACRO", &[&["R-ANEM-MACRO"]]),
        ("SYNTH-ACD", &[&["R-ANEM-ACD", "R-INF-INFLAM"]]),
        ("SYNTH-NORMO", &[&["R-ANEM-NORMO"]]),
        ("SYNTH-HYPO", &[&["R-THY-SUBHYPO"], &["R-THY-HYPO"]]),
        ("SYNTH-HYPER", &[&["R-THY-SUBHYPER"], &["R-THY-HYPER"]]),
        ("SYNTH-GLU", &[&["R-GLU-PRE"], &["R-GLU-DM"]]),
        ("SYNTH-KID", &[&["R-KID-LOWGFR"]]),
        ("SYNTH-HEP", &[&["R-LIV-HEPATO"]]),
        ("SYNTH-CHOL", &[&["R-LIV-CHOLEST"]]),
        ("SYNTH-MIXED", &[&["R-LIV-MIXED"]]),
        ("SYNTH-INFB", &[&["R-INF-NEUTRO"]]),
        ("SYNTH-INFV", &[&["R-INF-LYMPHO", "R-INF-INFLAM"]]),
    ];
    let patients = snap["patients"].as_object().unwrap();
    assert_eq!(patients.len(), expect.len());
    for (pid, per_visit) in expect {
        let recs = patients[*pid].as_array().unwrap();
        assert_eq!(recs.len(), per_visit.len(), "{pid}");
        for (rec, want) in recs.iter().zip(per_visit.iter()) {
            let got: Vec<&str> = rec["matches"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| m["rule_id"].as_str().unwrap())
                .collect();
            assert_eq!(&got, want, "{pid}");
        }
    }
}

#[test]
fn every_rule_is_exercised() {
    let snap = snap();
    let mut seen = std::collections::BTreeSet::new();
    for recs in snap["patients"].as_object().unwrap().values() {
        for r in recs.as_array().unwrap() {
            for m in r["matches"].as_array().unwrap() {
                seen.insert(m["rule_id"].as_str().unwrap().to_string());
            }
        }
    }
    assert_eq!(seen.len(), 17);
    assert_eq!(rules().len(), 17);
}

#[test]
fn evidence_is_transparent() {
    let snap = snap();
    let m = &snap["patients"]["SYNTH-IDA"][0]["matches"][0];
    assert!(m["wording"]
        .as_str()
        .unwrap()
        .starts_with("Pattern consistent with iron-deficiency anemia"));
    let mut codes = std::collections::BTreeSet::new();
    for key in ["required", "any_of", "supporting"] {
        for c in m[key].as_array().unwrap() {
            codes.insert(c["code"].as_str().unwrap().to_string());
        }
    }
    let want: std::collections::BTreeSet<_> =
        ["HGB", "MCV", "FERRITIN", "TSAT", "RDW", "IRON", "TIBC"]
            .into_iter()
            .map(|s| s.to_string())
            .collect();
    assert_eq!(codes, want);
    assert_eq!(m["supporting_met"], 3);
    assert_eq!(m["supporting_total"], 3);
}

fn flags(pairs: &[(&str, f64, &str)]) -> Value {
    let mut m = serde_json::Map::new();
    for (k, x, s) in pairs {
        m.insert(
            (*k).into(),
            json!({"value": x, "low": 0, "high": 1, "status": s}),
        );
    }
    Value::Object(m)
}

#[test]
fn suppression_and_missing_data() {
    let below = "below range";
    let within = "within range";
    let above = "above range";
    let f = flags(&[
        ("HGB", 9.0, below),
        ("MCV", 90.0, within),
        ("FERRITIN", 100.0, within),
        ("CRP", 30.0, above),
    ]);
    let ids: Vec<_> = match_rules(&f)
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["rule_id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(ids, vec!["R-ANEM-ACD", "R-INF-INFLAM"]);
    let ids: Vec<_> = match_rules(&flags(&[("HGB", 9.0, below), ("MCV", 90.0, within)]))
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["rule_id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(ids, vec!["R-ANEM-NORMO"]);
    let ida = evaluate(
        &rules()[0],
        &flags(&[
            ("HGB", 9.0, below),
            ("MCV", 70.0, below),
            ("FERRITIN", 4.0, below),
        ]),
    )
    .unwrap();
    let missing: Vec<_> = ida["not_measured"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    assert_eq!(missing, vec!["IRON", "RDW", "TIBC", "TSAT"]);
    assert!(match_rules(&flags(&[("HGB", 9.0, below)]))
        .as_array()
        .unwrap()
        .is_empty());
}

#[test]
fn boundaries_are_inclusive_where_stated() {
    let ids = |f: Value| -> Vec<String> {
        match_rules(&f)
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["rule_id"].as_str().unwrap().to_string())
            .collect()
    };
    let snap = |a1c: f64, glu: f64| {
        flags(&[
            (
                "A1C",
                a1c,
                if a1c > 5.6 {
                    "above range"
                } else {
                    "within range"
                },
            ),
            ("GLU", glu, "within range"),
        ])
    };
    assert_eq!(ids(snap(6.5, 90.0)), vec!["R-GLU-DM"]);
    assert_eq!(ids(snap(6.4, 90.0)), vec!["R-GLU-PRE"]);
    assert_eq!(ids(snap(5.7, 90.0)), vec!["R-GLU-PRE"]);
    assert!(ids(snap(5.6, 90.0)).is_empty());
    assert_eq!(
        ids(flags(&[("GLU", 126.0, "above range")])),
        vec!["R-GLU-DM"]
    );
    assert_eq!(
        ids(flags(&[("GLU", 125.0, "above range")])),
        vec!["R-GLU-PRE"]
    );
    assert_eq!(
        ids(flags(&[("GLU", 100.0, "above range")])),
        vec!["R-GLU-PRE"]
    );
    assert!(ids(flags(&[("GLU", 99.0, "within range")])).is_empty());
    assert!(ids(flags(&[("EGFR", 60.0, "within range")])).is_empty());
    assert_eq!(
        ids(flags(&[("EGFR", 59.9, "below range")])),
        vec!["R-KID-LOWGFR"]
    );
}

#[test]
fn cond_validation() {
    assert!(Cond::new("NOPE", "low", None).is_err());
    assert!(Cond::new("HGB", "ge", None).is_err());
    assert!(Cond::new("HGB", "low", Some(3.0)).is_err());
    assert!(Cond::new("HGB", "maybe", None).is_err());
}

#[test]
fn rule_table_is_well_formed() {
    let ids: Vec<_> = rules().iter().map(|r| r.id).collect();
    let set: std::collections::BTreeSet<_> = ids.iter().copied().collect();
    assert_eq!(set.len(), ids.len());
    for r in rules() {
        assert!(!r.required.is_empty() || !r.any_of.is_empty());
        assert!(r.suppressed_by.iter().all(|s| ids.contains(s)));
        assert!(!r.refs.is_empty() && !r.limitations.is_empty());
    }
}

#[test]
fn egfr_reference_points() {
    assert!((egfr_ckd_epi_2021(1.0, 50, "M") - 91.0).abs() < 1.0);
    assert!((egfr_ckd_epi_2021(0.8, 50, "F") - 90.3).abs() < 1.0);
    assert!((egfr_ckd_epi_2021(2.1, 72, "M") - 32.8).abs() < 0.5);
    assert!(egfr_ckd_epi_2021(1.5, 50, "M") < egfr_ckd_epi_2021(1.0, 50, "M"));
}

#[test]
fn derived_values_and_sex_specific_ranges() {
    let snap = snap();
    let ida = &snap["patients"]["SYNTH-IDA"][0]["flags"];
    let tsat = ida["TSAT"]["value"].as_f64().unwrap();
    assert!((tsat - 100.0 * 28.0 / 460.0).abs() < 1e-9);
    assert_eq!(ida["TSAT"]["status"], "below range");
    let f = &snap["patients"]["SYNTH-NORMAL"][0]["flags"];
    assert_eq!(f["HGB"]["low"], 12.0);
    assert_eq!(f["HGB"]["high"], 15.5);
    assert_eq!(
        snap["patients"]["SYNTH-MACRO"][0]["flags"]["HGB"]["low"],
        13.5
    );
}

#[test]
fn reports_carry_notice_and_avoid_banned_language() {
    let s = snap();
    let text = format_text(&s, None, None);
    let md = format_markdown(&s, None, None);
    assert!(text.starts_with(NOTICE_FULL) && text.trim_end().ends_with(NOTICE_FULL));
    assert!(md.starts_with(&format!("> **{NOTICE_FULL}")));
    let banned = regex::Regex::new(
        r"(?i)\b(you have|you are diagnosed|diagnosed with|has been diagnosed|confirms?|definitive(ly)?|proves?|treat(ed|ment|ing)?|therapy|prescri\w+|dos(e|age)|supplement\w*|cure[sd]?)\b",
    )
    .unwrap();
    assert!(!banned.is_match(&text.replace(NOTICE_FULL, "")));
    for a in analytes().values() {
        assert!(!banned.is_match(a.name));
    }
}

#[test]
fn output_has_no_diagnosis_or_treatment_language() {
    reports_carry_notice_and_avoid_banned_language();
}

struct Dbl {
    kind: String,
}
struct Src {
    kind: String,
}
struct Cap {
    kind: String,
}
static GOT: std::sync::Mutex<Option<f64>> = std::sync::Mutex::new(None);

impl Glyph for Dbl {
    fn kind(&self) -> &str {
        &self.kind
    }
    fn set_kind(&mut self, kind: &str) {
        self.kind = kind.into();
    }
    fn inputs(&self) -> &'static [&'static str] {
        &["i"]
    }
    fn outputs(&self) -> &'static [&'static str] {
        &["o"]
    }
    fn step(&mut self, inputs: &HashMap<String, Value>) -> Result<HashMap<String, Value>, String> {
        let v = inputs["i"].as_f64().unwrap() * 2.0;
        let mut o = HashMap::new();
        o.insert("o".into(), json!(v));
        Ok(o)
    }
}
impl Glyph for Src {
    fn kind(&self) -> &str {
        &self.kind
    }
    fn set_kind(&mut self, kind: &str) {
        self.kind = kind.into();
    }
    fn inputs(&self) -> &'static [&'static str] {
        &[]
    }
    fn outputs(&self) -> &'static [&'static str] {
        &["o"]
    }
    fn step(&mut self, _inputs: &HashMap<String, Value>) -> Result<HashMap<String, Value>, String> {
        let mut o = HashMap::new();
        o.insert("o".into(), json!(3));
        Ok(o)
    }
}
impl Glyph for Cap {
    fn kind(&self) -> &str {
        &self.kind
    }
    fn set_kind(&mut self, kind: &str) {
        self.kind = kind.into();
    }
    fn inputs(&self) -> &'static [&'static str] {
        &["i"]
    }
    fn outputs(&self) -> &'static [&'static str] {
        &[]
    }
    fn step(&mut self, inputs: &HashMap<String, Value>) -> Result<HashMap<String, Value>, String> {
        *GOT.lock().unwrap() = inputs["i"].as_f64();
        Ok(HashMap::new())
    }
}

fn test_reg() -> Registry {
    let mut r = Registry::new();
    r.insert("src".into(), |_| {
        Ok(Box::new(Src { kind: "src".into() }) as Box<dyn Glyph>)
    });
    r.insert("dbl".into(), |_| {
        Ok(Box::new(Dbl { kind: "dbl".into() }) as Box<dyn Glyph>)
    });
    r.insert("cap".into(), |_| {
        Ok(Box::new(Cap { kind: "cap".into() }) as Box<dyn Glyph>)
    });
    r
}

#[test]
fn engine_runs_in_dependency_order() {
    let mut n = Network::new(
        "glyph c cap\nglyph b dbl\nglyph a src\nconnect a.o -> b.i\nconnect b.o -> c.i\n",
        &test_reg(),
    )
    .unwrap();
    assert_eq!(n.order, vec!["a", "b", "c"]);
    n.run().unwrap();
    assert_eq!(*GOT.lock().unwrap(), Some(6.0));
}

#[test]
fn network_rejects_bad_files() {
    let cases = [
        "glyph a src\nglyph a src\n",
        "glyph a nope\n",
        "glyph a src -x\n",
        "glyph a src\nglyph b dbl\nconnect a.o -> b.zz\n",
        "glyph a src\nglyph b dbl\n",
        "glyph a src\nglyph b dbl\nconnect a.o -> b.i\nconnect a.o -> b.i\n",
        "glyph a src\nconnect a.o -> ghost.i\n",
        "run everything\n",
        "glyph bad-id! src\n",
        "connect a.o b.i\n",
    ];
    for text in cases {
        assert!(parse_network(text, &test_reg()).is_err(), "{text}");
    }
}

#[test]
fn cycle_detected() {
    assert!(Network::new(
        "glyph a dbl\nglyph b dbl\nconnect a.o -> b.i\nconnect b.o -> a.i\n",
        &test_reg()
    )
    .is_err());
}

#[test]
fn size_limits() {
    assert!(parse_network(&"# x\n".repeat(600), &test_reg()).is_err());
    let many: String = (0..70).map(|i| format!("glyph g{i} src\n")).collect();
    assert!(parse_network(&many, &test_reg()).is_err());
}

#[test]
fn shipped_network_is_valid() {
    Pipeline::new().unwrap();
    let bad = format!("{NETWORK_TEXT}glyph 9 ingest\n");
    assert!(Pipeline::from_network(&bad).is_err());
}

#[test]
fn glyph_params_are_validated() {
    let bad = NETWORK_TEXT.replace("-margin 0.1", "-margin 7");
    assert!(Pipeline::from_network(&bad).is_err());
    let g = glyphs();
    let mut keys: Vec<_> = g.keys().cloned().collect();
    keys.sort();
    assert_eq!(
        keys,
        vec!["flag", "ingest", "normalize", "pattern", "report"]
    );
}

#[test]
fn py_g_matches_python_for_ranges() {
    assert_eq!(py_g(12.0), "12");
    assert_eq!(py_g(15.5), "15.5");
    assert_eq!(py_g(4.1), "4.1");
    assert_eq!(py_g(0.4), "0.4");
    let _ = analyte("HGB");
    let _ = Param::Int(1);
}
