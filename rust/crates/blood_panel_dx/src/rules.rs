// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! Transparent rule table: out-of-range patterns -> CANDIDATE conditions.
//!
//! Each rule is plain data.  A rule *fires* when every `required` criterion holds and, if
//! `any_of` is given, at least one of those holds.  `supporting` criteria never block a rule;
//! they are reported so the reader can see how many extra pieces of evidence line up.
//! A rule listed in `suppressed_by` is not shown when one of those rules fired.
//!
//! Output wording is always "pattern consistent with ..." and never a diagnosis.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use indexmap::IndexMap;
use serde_json::{json, Map, Value};

use crate::analytes::{analyte, analytes};
use crate::fmtutil::py_g;
use crate::NOTICE_FULL;

#[derive(Clone, Copy, Debug)]
pub struct Cond {
    pub code: &'static str,
    pub op: &'static str,
    pub value: Option<f64>,
}

impl Cond {
    pub fn new(code: &'static str, op: &'static str, value: Option<f64>) -> Result<Self, String> {
        let c = Self { code, op, value };
        c.validate()?;
        Ok(c)
    }

    pub fn validate(&self) -> Result<(), String> {
        const OPS: &[&str] = &[
            "low", "high", "normal", "not_low", "not_high", "ge", "gt", "le", "lt",
        ];
        let needs_value = matches!(self.op, "ge" | "gt" | "le" | "lt");
        if analyte(self.code).is_none()
            || !OPS.contains(&self.op)
            || (needs_value != self.value.is_some())
        {
            return Err(format!("bad criterion {self:?}"));
        }
        Ok(())
    }

    pub fn text(&self) -> String {
        let a = analyte(self.code).expect("analyte");
        let txt = match self.op {
            "low" => "below range".to_string(),
            "high" => "above range".to_string(),
            "normal" => "within range".to_string(),
            "not_low" => "not below range".to_string(),
            "not_high" => "not above range".to_string(),
            "ge" => format!(">= {} {}", py_g(self.value.unwrap()), a.unit),
            "gt" => format!("> {} {}", py_g(self.value.unwrap()), a.unit),
            "le" => format!("<= {} {}", py_g(self.value.unwrap()), a.unit),
            "lt" => format!("< {} {}", py_g(self.value.unwrap()), a.unit),
            _ => self.op.to_string(),
        };
        format!("{} {txt}", a.name)
    }

    pub fn holds(&self, flag: Option<&Value>) -> Option<bool> {
        let flag = flag?;
        let s = flag.get("status").and_then(|x| x.as_str()).unwrap_or("");
        let v = flag.get("value").and_then(|x| x.as_f64()).unwrap_or(0.0);
        Some(match self.op {
            "low" => s == "below range",
            "high" => s == "above range",
            "normal" => s == "within range",
            "not_low" => s != "below range",
            "not_high" => s != "above range",
            "ge" => v >= self.value.unwrap(),
            "gt" => v > self.value.unwrap(),
            "le" => v <= self.value.unwrap(),
            "lt" => v < self.value.unwrap(),
            _ => false,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub id: &'static str,
    pub family: &'static str,
    pub label: &'static str,
    pub required: Vec<Cond>,
    pub any_of: Vec<Cond>,
    pub supporting: Vec<Cond>,
    pub suppressed_by: &'static [&'static str],
    pub limitations: &'static str,
    pub refs: &'static [&'static str],
}

const fn c(code: &'static str, op: &'static str) -> Cond {
    Cond {
        code,
        op,
        value: None,
    }
}
const fn cv(code: &'static str, op: &'static str, value: f64) -> Cond {
    Cond {
        code,
        op,
        value: Some(value),
    }
}

static RULES: OnceLock<Vec<Rule>> = OnceLock::new();

pub fn rules() -> &'static [Rule] {
    RULES.get_or_init(|| {
        vec![
            Rule {
                id: "R-ANEM-IDA",
                family: "Anemia",
                label: "iron-deficiency anemia",
                required: vec![c("HGB", "low"), c("MCV", "low")],
                any_of: vec![c("FERRITIN", "low"), c("TSAT", "low")],
                supporting: vec![c("RDW", "high"), c("IRON", "low"), c("TIBC", "high")],
                suppressed_by: &[],
                limitations: "Other causes of small red cells (for example thalassemia traits) can look similar; ferritin also rises with inflammation.",
                refs: &["WHO-HB-2011", "AGA-IDA-2020", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-ANEM-MACRO",
                family: "Anemia",
                label: "macrocytic anemia (large red cells)",
                required: vec![c("HGB", "low"), c("MCV", "high")],
                any_of: Vec::new(),
                supporting: vec![c("B12", "low"), c("FOLATE", "low"), c("RDW", "high")],
                suppressed_by: &[],
                limitations: "Large red cells have many possible causes, including medications, alcohol, liver and thyroid conditions.",
                refs: &["WHO-HB-2011", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-ANEM-ACD",
                family: "Anemia",
                label: "anemia of chronic disease or inflammation",
                required: vec![c("HGB", "low"), c("MCV", "not_high"), c("FERRITIN", "not_low")],
                any_of: vec![c("CRP", "high"), c("ESR", "high")],
                supporting: vec![c("IRON", "low"), c("TSAT", "low"), c("TIBC", "low")],
                suppressed_by: &[],
                limitations: "Iron deficiency can coexist with inflammation and is hard to separate using these tests alone.",
                refs: &["WHO-HB-2011", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-ANEM-NORMO",
                family: "Anemia",
                label: "normocytic anemia (nonspecific)",
                required: vec![c("HGB", "low"), c("MCV", "normal")],
                any_of: Vec::new(),
                supporting: Vec::new(),
                suppressed_by: &["R-ANEM-ACD"],
                limitations: "A nonspecific pattern with many possible causes.",
                refs: &["WHO-HB-2011", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-THY-HYPO",
                family: "Thyroid",
                label: "underactive thyroid (hypothyroid pattern: high TSH with low free T4)",
                required: vec![c("TSH", "high"), c("FT4", "low")],
                any_of: Vec::new(),
                supporting: Vec::new(),
                suppressed_by: &[],
                limitations: "Acute illness and some medications can shift thyroid tests temporarily.",
                refs: &["ATA-HYPO-2014", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-THY-SUBHYPO",
                family: "Thyroid",
                label: "mildly underactive thyroid (subclinical hypothyroid pattern: high TSH, free T4 within range)",
                required: vec![c("TSH", "high"), c("FT4", "normal")],
                any_of: Vec::new(),
                supporting: Vec::new(),
                suppressed_by: &[],
                limitations: "Often needs repeat testing before it means anything.",
                refs: &["ATA-HYPO-2014", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-THY-HYPER",
                family: "Thyroid",
                label: "overactive thyroid (hyperthyroid pattern: low TSH with high free T4)",
                required: vec![c("TSH", "low"), c("FT4", "high")],
                any_of: Vec::new(),
                supporting: Vec::new(),
                suppressed_by: &[],
                limitations: "Acute illness and some medications can shift thyroid tests temporarily.",
                refs: &["ATA-HYPER-2016", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-THY-SUBHYPER",
                family: "Thyroid",
                label: "mildly overactive thyroid (subclinical hyperthyroid pattern: low TSH, free T4 within range)",
                required: vec![c("TSH", "low"), c("FT4", "normal")],
                any_of: Vec::new(),
                supporting: Vec::new(),
                suppressed_by: &[],
                limitations: "Often needs repeat testing before it means anything.",
                refs: &["ATA-HYPER-2016", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-GLU-DM",
                family: "Glucose",
                label: "diabetes (A1c or fasting glucose in the diabetes range)",
                required: Vec::new(),
                any_of: vec![cv("A1C", "ge", 6.5), cv("GLU", "ge", 126.0)],
                supporting: Vec::new(),
                suppressed_by: &[],
                limitations: "Standards call for confirmation with a repeat test; one panel cannot establish this, and fasting status is assumed.",
                refs: &["ADA-SOC"],
            },
            Rule {
                id: "R-GLU-PRE",
                family: "Glucose",
                label: "prediabetes (A1c or fasting glucose in the prediabetes range)",
                required: Vec::new(),
                any_of: vec![cv("A1C", "ge", 5.7), cv("GLU", "ge", 100.0)],
                supporting: Vec::new(),
                suppressed_by: &["R-GLU-DM"],
                limitations: "Fasting status is assumed; repeat testing is usual.",
                refs: &["ADA-SOC"],
            },
            Rule {
                id: "R-KID-LOWGFR",
                family: "Kidney",
                label: "reduced kidney filtration (low estimated GFR)",
                required: vec![cv("EGFR", "lt", 60.0)],
                any_of: Vec::new(),
                supporting: vec![c("CREAT", "high"), c("BUN", "high")],
                suppressed_by: &[],
                limitations: "Chronic kidney disease requires reduced function persisting 3 months or more plus other markers; this tool sees one time point. Muscle mass, diet and hydration affect creatinine.",
                refs: &["KDIGO-CKD-2012", "CKDEPI-2021"],
            },
            Rule {
                id: "R-LIV-HEPATO",
                family: "Liver",
                label: "a hepatocellular liver-enzyme pattern (ALT/AST elevated, ALP not elevated)",
                required: vec![c("ALP", "not_high")],
                any_of: vec![c("ALT", "high"), c("AST", "high")],
                supporting: vec![c("ALT", "high"), c("AST", "high"), c("BILI", "high")],
                suppressed_by: &[],
                limitations: "Enzyme elevations are nonspecific; muscle injury, medications, alcohol and many other factors can contribute.",
                refs: &["ACG-LIVER-2017", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-LIV-CHOLEST",
                family: "Liver",
                label: "a cholestatic liver-enzyme pattern (ALP and GGT elevated)",
                required: vec![c("ALP", "high"), c("GGT", "high")],
                any_of: Vec::new(),
                supporting: vec![c("BILI", "high")],
                suppressed_by: &[],
                limitations: "ALP also rises with bone conditions and pregnancy; GGT helps separate liver from bone sources.",
                refs: &["ACG-LIVER-2017", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-LIV-MIXED",
                family: "Liver",
                label: "a mixed liver-enzyme pattern (ALT/AST and ALP elevated)",
                required: vec![c("ALP", "high")],
                any_of: vec![c("ALT", "high"), c("AST", "high")],
                supporting: vec![c("GGT", "high"), c("BILI", "high")],
                suppressed_by: &[],
                limitations: "Enzyme elevations are nonspecific and have many possible causes.",
                refs: &["ACG-LIVER-2017", "MEDLINEPLUS"],
            },
            Rule {
                id: "R-INF-NEUTRO",
                family: "Infection / inflammation",
                label: "a neutrophil-predominant white-cell pattern (seen with bacterial infection and other acute inflammation)",
                required: vec![c("WBC", "high"), c("ANC", "high")],
                any_of: Vec::new(),
                supporting: vec![c("CRP", "high"), c("ESR", "high")],
                suppressed_by: &[],
                limitations: "Steroids, stress and smoking also raise neutrophils.",
                refs: &["MEDLINEPLUS"],
            },
            Rule {
                id: "R-INF-LYMPHO",
                family: "Infection / inflammation",
                label: "a lymphocyte-predominant white-cell pattern (seen with some viral infections among other causes)",
                required: vec![c("ALC", "high"), c("ANC", "not_high")],
                any_of: Vec::new(),
                supporting: vec![c("WBC", "high"), c("CRP", "high")],
                suppressed_by: &[],
                limitations: "Many causes, including recovery from other illnesses.",
                refs: &["MEDLINEPLUS"],
            },
            Rule {
                id: "R-INF-INFLAM",
                family: "Infection / inflammation",
                label: "nonspecific inflammation (raised CRP and/or ESR)",
                required: Vec::new(),
                any_of: vec![c("CRP", "high"), c("ESR", "high")],
                supporting: Vec::new(),
                suppressed_by: &["R-INF-NEUTRO"],
                limitations: "Raised markers say that something is going on, not what; age, obesity and many conditions affect them.",
                refs: &["MEDLINEPLUS"],
            },
        ]
    })
}

pub fn references() -> Value {
    let mut m = Map::new();
    let pairs = [
        ("WHO-HB-2011", "WHO. Haemoglobin concentrations for the diagnosis of anaemia and assessment of severity. WHO/NMH/NHD/MNM/11.1 (2011). https://www.who.int/publications/i/item/WHO-NMH-NHD-MNM-11.1"),
        ("AGA-IDA-2020", "Ko CW, et al. AGA Clinical Practice Guidelines on the Gastrointestinal Evaluation of Iron Deficiency Anemia. Gastroenterology 2020;159:1085-1094."),
        ("ADA-SOC", "American Diabetes Association. Standards of Care in Diabetes, section on Diagnosis and Classification of Diabetes (current edition). Diabetes Care. https://diabetesjournals.org/care"),
        ("KDIGO-CKD-2012", "KDIGO 2012 Clinical Practice Guideline for the Evaluation and Management of Chronic Kidney Disease. Kidney Int Suppl 2013;3:1-150."),
        ("CKDEPI-2021", "Inker LA, et al. New Creatinine- and Cystatin C-Based Equations to Estimate GFR without Race. N Engl J Med 2021;385:1737-1749. doi:10.1056/NEJMoa2102953"),
        ("ATA-HYPO-2014", "Jonklaas J, et al. Guidelines for the Treatment of Hypothyroidism (American Thyroid Association). Thyroid 2014;24:1670-1751. (Used only for how the TSH / free T4 pattern is described.)"),
        ("ATA-HYPER-2016", "Ross DS, et al. 2016 American Thyroid Association Guidelines for Diagnosis and Management of Hyperthyroidism. Thyroid 2016;26:1343-1421. (Used only for how the TSH / free T4 pattern is described.)"),
        ("ACG-LIVER-2017", "Kwo PY, Cohen SM, Lim JK. ACG Clinical Guideline: Evaluation of Abnormal Liver Chemistries. Am J Gastroenterol 2017;112:18-35."),
        ("MEDLINEPLUS", "MedlinePlus (U.S. National Library of Medicine) Lab Tests pages: general descriptions and typical adult reference ranges. https://medlineplus.gov/lab-tests/"),
    ];
    for (k, v) in pairs {
        m.insert(k.into(), json!(v));
    }
    Value::Object(m)
}

fn show(c: &Cond, flags: &Value) -> Value {
    let f = flags.get(c.code);
    let held = c.holds(f);
    let mut rec = Map::new();
    rec.insert("criterion".into(), json!(c.text()));
    rec.insert("code".into(), json!(c.code));
    rec.insert(
        "met".into(),
        match held {
            Some(true) => json!(true),
            Some(false) => json!(false),
            None => Value::Null,
        },
    );
    if let Some(flag) = f {
        rec.insert(
            "value".into(),
            flag.get("value").cloned().unwrap_or(Value::Null),
        );
        rec.insert(
            "low".into(),
            flag.get("low").cloned().unwrap_or(Value::Null),
        );
        rec.insert(
            "high".into(),
            flag.get("high").cloned().unwrap_or(Value::Null),
        );
        rec.insert(
            "status".into(),
            flag.get("status").cloned().unwrap_or(Value::Null),
        );
    }
    Value::Object(rec)
}

pub fn evaluate(rule: &Rule, flags: &Value) -> Option<Value> {
    let req: Vec<Value> = rule.required.iter().map(|c| show(c, flags)).collect();
    let anyo: Vec<Value> = rule.any_of.iter().map(|c| show(c, flags)).collect();
    let sup: Vec<Value> = rule.supporting.iter().map(|c| show(c, flags)).collect();
    if !req.iter().all(|r| r.get("met") == Some(&json!(true))) {
        return None;
    }
    if !rule.any_of.is_empty() && !anyo.iter().any(|r| r.get("met") == Some(&json!(true))) {
        return None;
    }
    let supporting_met = sup
        .iter()
        .filter(|s| s.get("met") == Some(&json!(true)))
        .count();
    let mut missing = BTreeSet::new();
    for r in req.iter().chain(anyo.iter()).chain(sup.iter()) {
        if r.get("met") == Some(&Value::Null) {
            if let Some(code) = r.get("code").and_then(|x| x.as_str()) {
                missing.insert(code.to_string());
            }
        }
    }
    Some(json!({
        "rule_id": rule.id,
        "family": rule.family,
        "label": rule.label,
        "wording": format!("Pattern consistent with {}. Consider discussing these results with a licensed clinician.", rule.label),
        "required": req,
        "any_of": anyo,
        "supporting": sup,
        "supporting_met": supporting_met,
        "supporting_total": sup.len(),
        "not_measured": missing.into_iter().collect::<Vec<_>>(),
        "limitations": rule.limitations,
        "refs": rule.refs,
    }))
}

pub fn match_rules(flags: &Value) -> Value {
    let mut fired: IndexMap<&str, Option<Value>> = IndexMap::new();
    for r in rules() {
        fired.insert(r.id, evaluate(r, flags));
    }
    let mut out = Vec::new();
    for r in rules() {
        if let Some(Some(m)) = fired.get(r.id) {
            let suppressed = r
                .suppressed_by
                .iter()
                .any(|s| matches!(fired.get(*s), Some(Some(_))));
            if !suppressed {
                out.push(m.clone());
            }
        }
    }
    json!(out)
}

pub fn rules_markdown() -> String {
    let mut out = vec![
        "# Candidate-pattern rules".to_string(),
        String::new(),
        format!("> **{NOTICE_FULL}**"),
        String::new(),
        "Generated from `blood_panel_dx/rules.py` by `python scripts/gen_rules_doc.py`. Do not edit by hand.".to_string(),
        String::new(),
        "A rule fires when **all** *Required* criteria hold and, if present, **at least one** *Any of* criterion holds. *Supporting* criteria never block a rule; they are shown as extra evidence. Every result is worded \"Pattern consistent with ...\" and is a prompt for a conversation with a licensed clinician, never a diagnosis.".to_string(),
        String::new(),
    ];
    for r in rules() {
        out.push(format!("## {}: {}", r.id, r.label));
        out.push(String::new());
        out.push(format!("*Family:* {}", r.family));
        out.push(String::new());
        let req = if r.required.is_empty() {
            "(none)".into()
        } else {
            r.required
                .iter()
                .map(|c| c.text())
                .collect::<Vec<_>>()
                .join("; ")
        };
        let any = if r.any_of.is_empty() {
            "(none)".into()
        } else {
            r.any_of
                .iter()
                .map(|c| c.text())
                .collect::<Vec<_>>()
                .join(" **or** ")
        };
        let sup = if r.supporting.is_empty() {
            "(none)".into()
        } else {
            r.supporting
                .iter()
                .map(|c| c.text())
                .collect::<Vec<_>>()
                .join("; ")
        };
        out.push(format!("*Required:* {req}"));
        out.push(String::new());
        out.push(format!("*Any of:* {any}"));
        out.push(String::new());
        out.push(format!("*Supporting:* {sup}"));
        if !r.suppressed_by.is_empty() {
            out.push(String::new());
            out.push(format!(
                "*Hidden when these also fire:* {}",
                r.suppressed_by.join(", ")
            ));
        }
        out.push(String::new());
        out.push(format!("*Limitations:* {}", r.limitations));
        out.push(String::new());
        out.push(format!("*Sources:* {}", r.refs.join(", ")));
        out.push(String::new());
    }
    out.push("## Sources".into());
    out.push(String::new());
    if let Some(obj) = references().as_object() {
        for (k, v) in obj {
            out.push(format!("* **{k}**: {}", v.as_str().unwrap_or("")));
        }
    }
    out.push(String::new());
    out.join("\n")
}

pub fn rule_by_id(id: &str) -> Option<&'static Rule> {
    rules().iter().find(|r| r.id == id)
}

#[allow(dead_code)]
fn _keep_analytes() {
    let _ = analytes();
}
