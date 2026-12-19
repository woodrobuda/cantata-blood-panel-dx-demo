// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! Analyte catalogue with ILLUSTRATIVE adult reference ranges.
//!
//! Real ranges differ by laboratory, assay, age, sex, pregnancy and population. The values here
//! are typical adult figures of the kind published in public patient-education sources (see
//! docs/REFERENCES.md) rounded for a teaching demo; they are not a clinical standard.

use indexmap::IndexMap;
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct Analyte {
    pub code: &'static str,
    pub name: &'static str,
    pub unit: &'static str,
    pub group: &'static str,
    pub low: f64,
    pub high: f64,
    pub low_f: Option<f64>,
    pub high_f: Option<f64>,
    pub derived: bool,
    pub decimals: usize,
}

impl Analyte {
    pub fn range_for(&self, sex: &str) -> (f64, f64) {
        if sex == "F" {
            if let (Some(lo), Some(hi)) = (self.low_f, self.high_f) {
                return (lo, hi);
            }
        }
        (self.low, self.high)
    }
}

const fn a(
    code: &'static str,
    name: &'static str,
    unit: &'static str,
    group: &'static str,
    low: f64,
    high: f64,
) -> Analyte {
    Analyte {
        code,
        name,
        unit,
        group,
        low,
        high,
        low_f: None,
        high_f: None,
        derived: false,
        decimals: 1,
    }
}

fn catalog() -> Vec<Analyte> {
    vec![
        a("WBC", "White blood cells", "10^3/uL", "CBC", 4.5, 11.0),
        a("ANC", "Neutrophils (absolute)", "10^3/uL", "CBC", 1.8, 7.7),
        a("ALC", "Lymphocytes (absolute)", "10^3/uL", "CBC", 1.0, 4.8),
        Analyte {
            low_f: Some(4.1),
            high_f: Some(5.1),
            decimals: 2,
            ..a("RBC", "Red blood cells", "10^6/uL", "CBC", 4.5, 5.9)
        },
        Analyte {
            low_f: Some(12.0),
            high_f: Some(15.5),
            ..a("HGB", "Hemoglobin", "g/dL", "CBC", 13.5, 17.5)
        },
        Analyte {
            low_f: Some(36.0),
            high_f: Some(46.0),
            ..a("HCT", "Hematocrit", "%", "CBC", 41.0, 53.0)
        },
        a("MCV", "Mean corpuscular volume", "fL", "CBC", 80.0, 100.0),
        a("RDW", "Red cell distribution width", "%", "CBC", 11.5, 14.5),
        Analyte {
            decimals: 0,
            ..a("PLT", "Platelets", "10^3/uL", "CBC", 150.0, 400.0)
        },
        Analyte {
            low_f: Some(11.0),
            high_f: Some(307.0),
            decimals: 0,
            ..a(
                "FERRITIN",
                "Ferritin",
                "ng/mL",
                "Iron and vitamins",
                24.0,
                336.0,
            )
        },
        Analyte {
            low_f: Some(50.0),
            high_f: Some(170.0),
            decimals: 0,
            ..a(
                "IRON",
                "Serum iron",
                "ug/dL",
                "Iron and vitamins",
                65.0,
                175.0,
            )
        },
        Analyte {
            decimals: 0,
            ..a(
                "TIBC",
                "Total iron-binding capacity",
                "ug/dL",
                "Iron and vitamins",
                250.0,
                450.0,
            )
        },
        Analyte {
            derived: true,
            decimals: 0,
            ..a(
                "TSAT",
                "Transferrin saturation (iron / TIBC)",
                "%",
                "Iron and vitamins",
                20.0,
                50.0,
            )
        },
        Analyte {
            decimals: 0,
            ..a(
                "B12",
                "Vitamin B12",
                "pg/mL",
                "Iron and vitamins",
                200.0,
                900.0,
            )
        },
        a("FOLATE", "Folate", "ng/mL", "Iron and vitamins", 2.7, 17.0),
        Analyte {
            decimals: 2,
            ..a(
                "TSH",
                "Thyroid-stimulating hormone",
                "mIU/L",
                "Thyroid",
                0.4,
                4.0,
            )
        },
        Analyte {
            decimals: 2,
            ..a(
                "FT4",
                "Free thyroxine (free T4)",
                "ng/dL",
                "Thyroid",
                0.8,
                1.8,
            )
        },
        Analyte {
            decimals: 0,
            ..a("GLU", "Glucose (fasting)", "mg/dL", "Glucose", 70.0, 99.0)
        },
        a("A1C", "Hemoglobin A1c", "%", "Glucose", 4.0, 5.6),
        Analyte {
            decimals: 0,
            ..a("BUN", "Blood urea nitrogen", "mg/dL", "Kidney", 7.0, 20.0)
        },
        Analyte {
            low_f: Some(0.6),
            high_f: Some(1.1),
            decimals: 2,
            ..a("CREAT", "Creatinine", "mg/dL", "Kidney", 0.7, 1.3)
        },
        Analyte {
            derived: true,
            decimals: 0,
            ..a(
                "EGFR",
                "Estimated GFR (CKD-EPI 2021)",
                "mL/min/1.73m2",
                "Kidney",
                60.0,
                200.0,
            )
        },
        Analyte {
            decimals: 0,
            ..a("ALT", "Alanine aminotransferase", "U/L", "Liver", 7.0, 55.0)
        },
        Analyte {
            decimals: 0,
            ..a(
                "AST",
                "Aspartate aminotransferase",
                "U/L",
                "Liver",
                8.0,
                48.0,
            )
        },
        Analyte {
            decimals: 0,
            ..a("ALP", "Alkaline phosphatase", "U/L", "Liver", 44.0, 147.0)
        },
        Analyte {
            low_f: Some(5.0),
            high_f: Some(36.0),
            decimals: 0,
            ..a(
                "GGT",
                "Gamma-glutamyl transferase",
                "U/L",
                "Liver",
                8.0,
                61.0,
            )
        },
        a("BILI", "Total bilirubin", "mg/dL", "Liver", 0.1, 1.2),
        a("ALB", "Albumin", "g/dL", "Liver", 3.5, 5.0),
        a(
            "CRP",
            "C-reactive protein",
            "mg/L",
            "Inflammation",
            0.0,
            5.0,
        ),
        Analyte {
            low_f: Some(0.0),
            high_f: Some(20.0),
            decimals: 0,
            ..a(
                "ESR",
                "Erythrocyte sedimentation rate",
                "mm/hr",
                "Inflammation",
                0.0,
                15.0,
            )
        },
    ]
}

static ANALYTES: OnceLock<IndexMap<&'static str, Analyte>> = OnceLock::new();

pub fn analytes() -> &'static IndexMap<&'static str, Analyte> {
    ANALYTES.get_or_init(|| catalog().into_iter().map(|x| (x.code, x)).collect())
}

pub fn analyte(code: &str) -> Option<&'static Analyte> {
    analytes().get(code)
}

pub const MEASURED: &[&str] = &[
    "WBC", "ANC", "ALC", "RBC", "HGB", "HCT", "MCV", "RDW", "PLT", "FERRITIN", "IRON", "TIBC",
    "B12", "FOLATE", "TSH", "FT4", "GLU", "A1C", "BUN", "CREAT", "ALT", "AST", "ALP", "GGT",
    "BILI", "ALB", "CRP", "ESR",
];

pub const SEXES: &[&str] = &["F", "M"];
pub const MAX_VALUE: f64 = 100000.0;
pub const MIN_AGE: i32 = 18;
pub const MAX_AGE: i32 = 110;
