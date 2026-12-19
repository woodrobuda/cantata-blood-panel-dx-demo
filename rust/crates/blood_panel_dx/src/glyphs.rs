// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! The pipeline's glyphs: ingest -> normalize -> flag -> pattern -> report.
//!
//! NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. Synthetic data only.

use std::collections::{HashMap, VecDeque};

use indexmap::IndexMap;
use serde_json::{json, Map, Value};

use crate::analytes::{analyte, analytes};
use crate::glyphnet::{Glyph, Param, Registry};
use crate::rules::{match_rules, references, rules};
use crate::{NON_AFFILIATION, NOTICE_FULL};

pub const STATUS: [&str; 3] = ["below range", "within range", "above range"];

pub fn egfr_ckd_epi_2021(creat_mg_dl: f64, age: i32, sex: &str) -> f64 {
    let (kappa, alpha) = if sex == "F" {
        (0.7, -0.241)
    } else {
        (0.9, -0.302)
    };
    let r = creat_mg_dl / kappa;
    142.0
        * r.min(1.0).powf(alpha)
        * r.max(1.0).powf(-1.200)
        * 0.9938_f64.powi(age)
        * if sex == "F" { 1.012 } else { 1.0 }
}

fn num(
    params: &HashMap<String, Param>,
    key: &str,
    default: f64,
    lo: f64,
    hi: f64,
) -> Result<f64, String> {
    let v = match params.get(key) {
        None => default,
        Some(p) => p
            .as_f64()
            .ok_or_else(|| format!("-{key} must be a number between {lo} and {hi}"))?,
    };
    if !(lo..=hi).contains(&v) {
        return Err(format!("-{key} must be a number between {lo} and {hi}"));
    }
    Ok(v)
}

pub struct Ingest {
    kind: String,
    pub current: Option<Value>,
}

impl Ingest {
    pub fn create(_params: &HashMap<String, Param>) -> Result<Box<dyn Glyph>, String> {
        Ok(Box::new(Self {
            kind: "ingest".into(),
            current: None,
        }))
    }
}

impl Glyph for Ingest {
    fn kind(&self) -> &str {
        &self.kind
    }
    fn set_kind(&mut self, kind: &str) {
        self.kind = kind.to_string();
    }
    fn inputs(&self) -> &'static [&'static str] {
        &[]
    }
    fn outputs(&self) -> &'static [&'static str] {
        &["o"]
    }
    fn step(&mut self, _inputs: &HashMap<String, Value>) -> Result<HashMap<String, Value>, String> {
        let Some(cur) = &self.current else {
            return Err("ingest has no visit loaded".into());
        };
        let mut out = HashMap::new();
        out.insert("o".into(), cur.clone());
        Ok(out)
    }
    fn as_ingest(&mut self) -> Option<&mut Ingest> {
        Some(self)
    }
}

pub struct Normalize {
    kind: String,
}

impl Normalize {
    pub fn create(_params: &HashMap<String, Param>) -> Result<Box<dyn Glyph>, String> {
        Ok(Box::new(Self {
            kind: "normalize".into(),
        }))
    }
}

impl Glyph for Normalize {
    fn kind(&self) -> &str {
        &self.kind
    }
    fn set_kind(&mut self, kind: &str) {
        self.kind = kind.to_string();
    }
    fn inputs(&self) -> &'static [&'static str] {
        &["i"]
    }
    fn outputs(&self) -> &'static [&'static str] {
        &["o"]
    }
    fn step(&mut self, inputs: &HashMap<String, Value>) -> Result<HashMap<String, Value>, String> {
        let v = inputs.get("i").cloned().unwrap_or(Value::Null);
        let mut vals = v
            .get("values")
            .and_then(|x| x.as_object())
            .cloned()
            .unwrap_or_default();
        let tibc = vals.get("TIBC").and_then(|x| x.as_f64()).unwrap_or(0.0);
        if tibc != 0.0 {
            if let Some(iron) = vals.get("IRON").and_then(|x| x.as_f64()) {
                vals.insert("TSAT".into(), json!(100.0 * iron / tibc));
            }
        }
        let creat = vals.get("CREAT").and_then(|x| x.as_f64()).unwrap_or(0.0);
        if creat != 0.0 {
            let age = v.get("age").and_then(|x| x.as_i64()).unwrap_or(0) as i32;
            let sex = v.get("sex").and_then(|x| x.as_str()).unwrap_or("M");
            vals.insert("EGFR".into(), json!(egfr_ckd_epi_2021(creat, age, sex)));
        }
        let sex = v.get("sex").and_then(|x| x.as_str()).unwrap_or("M");
        let mut ranges = Map::new();
        for code in vals.keys() {
            if let Some(a) = analyte(code) {
                let (lo, hi) = a.range_for(sex);
                ranges.insert(code.clone(), json!([lo, hi]));
            }
        }
        let mut out_v = v.as_object().cloned().unwrap_or_default();
        out_v.insert("values".into(), Value::Object(vals));
        out_v.insert("ranges".into(), Value::Object(ranges));
        let mut out = HashMap::new();
        out.insert("o".into(), Value::Object(out_v));
        Ok(out)
    }
}

pub struct Flag {
    kind: String,
    margin: f64,
}

impl Flag {
    pub fn create(params: &HashMap<String, Param>) -> Result<Box<dyn Glyph>, String> {
        Ok(Box::new(Self {
            kind: "flag".into(),
            margin: num(params, "margin", 0.10, 0.0, 0.5)?,
        }))
    }
}

impl Glyph for Flag {
    fn kind(&self) -> &str {
        &self.kind
    }
    fn set_kind(&mut self, kind: &str) {
        self.kind = kind.to_string();
    }
    fn inputs(&self) -> &'static [&'static str] {
        &["i"]
    }
    fn outputs(&self) -> &'static [&'static str] {
        &["o"]
    }
    fn step(&mut self, inputs: &HashMap<String, Value>) -> Result<HashMap<String, Value>, String> {
        let v = inputs.get("i").cloned().unwrap_or(Value::Null);
        let values = v
            .get("values")
            .and_then(|x| x.as_object())
            .cloned()
            .unwrap_or_default();
        let ranges = v
            .get("ranges")
            .and_then(|x| x.as_object())
            .cloned()
            .unwrap_or_default();
        let mut flags = Map::new();
        for (code, val_v) in &values {
            let val = val_v.as_f64().unwrap_or(0.0);
            let rng = ranges.get(code).and_then(|x| x.as_array());
            let lo = rng
                .and_then(|a| a.first())
                .and_then(|x| x.as_f64())
                .unwrap_or(0.0);
            let hi = rng
                .and_then(|a| a.get(1))
                .and_then(|x| x.as_f64())
                .unwrap_or(1.0);
            let pos = (val - lo) / (hi - lo);
            let status = if val < lo {
                STATUS[0]
            } else if val > hi {
                STATUS[2]
            } else {
                STATUS[1]
            };
            let near_edge = status == STATUS[1] && (pos < self.margin || pos > 1.0 - self.margin);
            flags.insert(
                code.clone(),
                json!({
                    "value": val,
                    "low": lo,
                    "high": hi,
                    "status": status,
                    "pos": pos,
                    "near_edge": near_edge,
                }),
            );
        }
        let mut rec = Map::new();
        for k in ["patient", "age", "sex", "date"] {
            rec.insert(k.into(), v.get(k).cloned().unwrap_or(Value::Null));
        }
        rec.insert("flags".into(), Value::Object(flags));
        let mut out = HashMap::new();
        out.insert("o".into(), Value::Object(rec));
        Ok(out)
    }
}

pub struct Pattern {
    kind: String,
}

impl Pattern {
    pub fn create(_params: &HashMap<String, Param>) -> Result<Box<dyn Glyph>, String> {
        Ok(Box::new(Self {
            kind: "pattern".into(),
        }))
    }
}

impl Glyph for Pattern {
    fn kind(&self) -> &str {
        &self.kind
    }
    fn set_kind(&mut self, kind: &str) {
        self.kind = kind.to_string();
    }
    fn inputs(&self) -> &'static [&'static str] {
        &["i"]
    }
    fn outputs(&self) -> &'static [&'static str] {
        &["o"]
    }
    fn step(&mut self, inputs: &HashMap<String, Value>) -> Result<HashMap<String, Value>, String> {
        let flags = inputs
            .get("i")
            .and_then(|v| v.get("flags"))
            .cloned()
            .unwrap_or(json!({}));
        let mut out = HashMap::new();
        out.insert("o".into(), match_rules(&flags));
        Ok(out)
    }
}

pub struct Report {
    kind: String,
    maxlen: usize,
    pub records: VecDeque<Value>,
}

impl Report {
    pub fn create(params: &HashMap<String, Param>) -> Result<Box<dyn Glyph>, String> {
        let maxlen = num(params, "maxlen", 2000.0, 1.0, 20000.0)? as usize;
        Ok(Box::new(Self {
            kind: "report".into(),
            maxlen,
            records: VecDeque::new(),
        }))
    }

    pub fn snapshot(&self) -> Value {
        let mut patients: IndexMap<String, Vec<Value>> = IndexMap::new();
        for r in &self.records {
            let pid = r
                .get("patient")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            patients.entry(pid).or_default().push(r.clone());
        }
        let mut analytes_map = Map::new();
        for (c, a) in analytes() {
            analytes_map.insert(
                (*c).to_string(),
                json!({
                    "name": a.name,
                    "unit": a.unit,
                    "group": a.group,
                    "decimals": a.decimals,
                    "derived": a.derived,
                }),
            );
        }
        let mut rules_map = Map::new();
        for r in rules() {
            rules_map.insert(
                r.id.to_string(),
                json!({"label": r.label, "family": r.family}),
            );
        }
        json!({
            "notice": NOTICE_FULL,
            "non_affiliation": NON_AFFILIATION,
            "analytes": analytes_map,
            "rules": rules_map,
            "references": references(),
            "patients": patients,
        })
    }
}

impl Glyph for Report {
    fn kind(&self) -> &str {
        &self.kind
    }
    fn set_kind(&mut self, kind: &str) {
        self.kind = kind.to_string();
    }
    fn inputs(&self) -> &'static [&'static str] {
        &["flags", "matches"]
    }
    fn outputs(&self) -> &'static [&'static str] {
        &[]
    }
    fn step(&mut self, inputs: &HashMap<String, Value>) -> Result<HashMap<String, Value>, String> {
        let f = inputs.get("flags").cloned().unwrap_or(Value::Null);
        let m = inputs.get("matches").cloned().unwrap_or(json!([]));
        let mut counts = Map::new();
        for s in STATUS {
            counts.insert(s.to_string(), json!(0));
        }
        if let Some(flags) = f.get("flags").and_then(|x| x.as_object()) {
            for a in flags.values() {
                if let Some(st) = a.get("status").and_then(|x| x.as_str()) {
                    let n = counts.get(st).and_then(|x| x.as_i64()).unwrap_or(0) + 1;
                    counts.insert(st.to_string(), json!(n));
                }
            }
        }
        let rec = json!({
            "patient": f.get("patient").cloned().unwrap_or(Value::Null),
            "age": f.get("age").cloned().unwrap_or(Value::Null),
            "sex": f.get("sex").cloned().unwrap_or(Value::Null),
            "date": f.get("date").cloned().unwrap_or(Value::Null),
            "flags": f.get("flags").cloned().unwrap_or(json!({})),
            "counts": counts,
            "matches": m,
        });
        if self.records.len() == self.maxlen {
            self.records.pop_front();
        }
        self.records.push_back(rec);
        Ok(HashMap::new())
    }
    fn as_report(&self) -> Option<&Report> {
        Some(self)
    }
}

pub fn glyphs() -> Registry {
    let mut r = Registry::new();
    r.insert("ingest".into(), Ingest::create);
    r.insert("normalize".into(), Normalize::create);
    r.insert("flag".into(), Flag::create);
    r.insert("pattern".into(), Pattern::create);
    r.insert("report".into(), Report::create);
    r
}
