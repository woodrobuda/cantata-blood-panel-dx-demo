// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! Load and validate SYNTHETIC panel CSVs: patient_id,age,sex,visit_date,analyte,value (long format).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use regex::Regex;
use serde_json::{json, Map, Value};

use crate::analytes::{MAX_AGE, MAX_VALUE, MEASURED, MIN_AGE, SEXES};

pub const SAMPLE_CSV: &str = include_str!("../../../../blood_panel_dx/data/synthetic_panels.csv");
pub const FIELDS: [&str; 6] = ["patient_id", "age", "sex", "visit_date", "analyte", "value"];
pub const MAX_BYTES: u64 = 1_000_000;
pub const MAX_ROWS: usize = 20_000;
pub const MAX_PATIENTS: usize = 500;

#[derive(Clone, Debug)]
pub struct Visit {
    pub patient: String,
    pub age: i32,
    pub sex: String,
    pub date: String,
    pub values: IndexMap<String, f64>,
}

impl Visit {
    pub fn to_value(&self) -> Value {
        let mut vals = Map::new();
        for (k, v) in &self.values {
            vals.insert(k.clone(), json!(v));
        }
        json!({
            "patient": self.patient,
            "age": self.age,
            "sex": self.sex,
            "date": self.date,
            "values": vals,
        })
    }
}

fn pid_ok(pid: &str) -> bool {
    Regex::new(r"^[A-Za-z0-9_-]{1,32}$")
        .expect("pid")
        .is_match(pid)
}

fn iso_date(d: &str) -> bool {
    let re = Regex::new(r"^(\d{4})-(\d{2})-(\d{2})$").expect("date");
    let Some(c) = re.captures(d) else {
        return false;
    };
    let y: i32 = c[1].parse().unwrap_or(0);
    let m: u32 = c[2].parse().unwrap_or(0);
    let day: u32 = c[3].parse().unwrap_or(0);
    if !(1..=12).contains(&m) || day == 0 {
        return false;
    }
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let mdays = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    day <= mdays[(m - 1) as usize]
}

fn parse_python_int(s: &str) -> Option<i32> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    t.parse::<i32>().ok()
}

pub fn sample_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../blood_panel_dx/data/synthetic_panels.csv")
}

fn io_strerror(e: &std::io::Error) -> String {
    let msg = e.to_string();
    msg.rsplit_once(" (os error")
        .map(|(a, _)| a.to_string())
        .unwrap_or(msg)
}

pub fn load_panels(path: &str) -> Result<Vec<Visit>, String> {
    if path == "sample" {
        return load_panels_from_text(SAMPLE_CSV, "synthetic_panels.csv");
    }
    let p = Path::new(path);
    let meta = match fs::metadata(p) {
        Ok(m) => m,
        Err(e) => {
            return Err(format!("cannot read {}: {}", p.display(), io_strerror(&e)));
        }
    };
    if meta.len() > MAX_BYTES {
        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or(path);
        return Err(format!("{name}: file larger than {MAX_BYTES} bytes"));
    }
    let text = fs::read_to_string(p)
        .map_err(|e| format!("cannot read {}: {}", p.display(), io_strerror(&e)))?;
    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or(path);
    load_panels_from_text(&text, name)
}

pub fn load_panels_from_text(text: &str, _name: &str) -> Result<Vec<Visit>, String> {
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers = match rdr.headers() {
        Ok(h) => h.clone(),
        Err(_) => {
            return Err(format!("CSV header must be exactly: {}", FIELDS.join(",")));
        }
    };
    let names: Vec<&str> = headers.iter().collect();
    if names != FIELDS {
        return Err(format!("CSV header must be exactly: {}", FIELDS.join(",")));
    }
    let mut visits: IndexMap<(String, String), Visit> = IndexMap::new();
    let mut who: HashMap<String, (String, i32)> = HashMap::new();
    for (i, rec) in rdr.records().enumerate() {
        let n = i + 2;
        if n > MAX_ROWS {
            return Err(format!("more than {MAX_ROWS} rows"));
        }
        let row = rec.map_err(|e| e.to_string())?;
        let get = |idx: usize| row.get(idx).unwrap_or("").to_string();
        let pid = get(0);
        let age_s = get(1);
        let sex = get(2);
        let d = get(3);
        let code = get(4);
        let raw = get(5);
        if !pid_ok(&pid) {
            return Err(format!("line {n}: bad patient_id"));
        }
        if !SEXES.contains(&sex.as_str()) {
            return Err(format!("line {n}: sex must be one of ('F', 'M')"));
        }
        let Some(age) = parse_python_int(&age_s) else {
            return Err(format!("line {n}: age must be a whole number"));
        };
        if !(MIN_AGE..=MAX_AGE).contains(&age) {
            return Err(format!(
                "line {n}: age must be {MIN_AGE}-{MAX_AGE} (adult reference ranges only)"
            ));
        }
        match who.get(&pid) {
            Some(prev) if prev != &(sex.clone(), age) => {
                return Err(format!("line {n}: age/sex changes for {pid}"));
            }
            None => {
                who.insert(pid.clone(), (sex.clone(), age));
            }
            _ => {}
        }
        if who.len() > MAX_PATIENTS {
            return Err("too many patients".into());
        }
        if !iso_date(&d) {
            return Err(format!("line {n}: visit_date must be YYYY-MM-DD"));
        }
        if !MEASURED.contains(&code.as_str()) {
            let shown: String = code.chars().take(12).collect();
            return Err(format!(
                "line {n}: unknown or non-measurable analyte {shown:?}"
            ));
        }
        let v: f64 = raw
            .parse()
            .map_err(|_| format!("line {n}: value is not a number"))?;
        if !v.is_finite() || !(0.0..=MAX_VALUE).contains(&v) {
            return Err(format!("line {n}: value out of bounds"));
        }
        let key = (pid.clone(), d.clone());
        let vis = visits.entry(key).or_insert_with(|| Visit {
            patient: pid.clone(),
            age,
            sex: sex.clone(),
            date: d.clone(),
            values: IndexMap::new(),
        });
        if vis.values.contains_key(&code) {
            return Err(format!("line {n}: duplicate {code} for {pid} {d}"));
        }
        vis.values.insert(code, v);
    }
    if visits.is_empty() {
        return Err("no data rows".into());
    }
    let mut keys: Vec<(String, String)> = visits.keys().cloned().collect();
    keys.sort();
    Ok(keys
        .into_iter()
        .map(|k| visits.shift_remove(&k).unwrap())
        .collect())
}
