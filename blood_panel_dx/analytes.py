# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""Analyte catalogue with ILLUSTRATIVE adult reference ranges.

Real ranges differ by laboratory, assay, age, sex, pregnancy and population. The values here
are typical adult figures of the kind published in public patient-education sources (see
docs/REFERENCES.md) rounded for a teaching demo; they are not a clinical standard.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class Analyte:
    code: str
    name: str
    unit: str
    group: str
    low: float
    high: float
    low_f: float | None = None          # female override
    high_f: float | None = None
    derived: bool = False
    decimals: int = 1

    def range_for(self, sex: str) -> tuple[float, float]:
        if sex == "F" and self.low_f is not None and self.high_f is not None:
            return self.low_f, self.high_f
        return self.low, self.high


_A = Analyte
ANALYTES: dict[str, Analyte] = {a.code: a for a in (
    _A("WBC", "White blood cells", "10^3/uL", "CBC", 4.5, 11.0),
    _A("ANC", "Neutrophils (absolute)", "10^3/uL", "CBC", 1.8, 7.7),
    _A("ALC", "Lymphocytes (absolute)", "10^3/uL", "CBC", 1.0, 4.8),
    _A("RBC", "Red blood cells", "10^6/uL", "CBC", 4.5, 5.9, 4.1, 5.1, decimals=2),
    _A("HGB", "Hemoglobin", "g/dL", "CBC", 13.5, 17.5, 12.0, 15.5),
    _A("HCT", "Hematocrit", "%", "CBC", 41.0, 53.0, 36.0, 46.0),
    _A("MCV", "Mean corpuscular volume", "fL", "CBC", 80.0, 100.0),
    _A("RDW", "Red cell distribution width", "%", "CBC", 11.5, 14.5),
    _A("PLT", "Platelets", "10^3/uL", "CBC", 150.0, 400.0, decimals=0),
    _A("FERRITIN", "Ferritin", "ng/mL", "Iron and vitamins", 24.0, 336.0, 11.0, 307.0, decimals=0),
    _A("IRON", "Serum iron", "ug/dL", "Iron and vitamins", 65.0, 175.0, 50.0, 170.0, decimals=0),
    _A("TIBC", "Total iron-binding capacity", "ug/dL", "Iron and vitamins", 250.0, 450.0, decimals=0),
    _A("TSAT", "Transferrin saturation (iron / TIBC)", "%", "Iron and vitamins", 20.0, 50.0, derived=True, decimals=0),
    _A("B12", "Vitamin B12", "pg/mL", "Iron and vitamins", 200.0, 900.0, decimals=0),
    _A("FOLATE", "Folate", "ng/mL", "Iron and vitamins", 2.7, 17.0),
    _A("TSH", "Thyroid-stimulating hormone", "mIU/L", "Thyroid", 0.4, 4.0, decimals=2),
    _A("FT4", "Free thyroxine (free T4)", "ng/dL", "Thyroid", 0.8, 1.8, decimals=2),
    _A("GLU", "Glucose (fasting)", "mg/dL", "Glucose", 70.0, 99.0, decimals=0),
    _A("A1C", "Hemoglobin A1c", "%", "Glucose", 4.0, 5.6),
    _A("BUN", "Blood urea nitrogen", "mg/dL", "Kidney", 7.0, 20.0, decimals=0),
    _A("CREAT", "Creatinine", "mg/dL", "Kidney", 0.7, 1.3, 0.6, 1.1, decimals=2),
    _A("EGFR", "Estimated GFR (CKD-EPI 2021)", "mL/min/1.73m2", "Kidney", 60.0, 200.0, derived=True, decimals=0),
    _A("ALT", "Alanine aminotransferase", "U/L", "Liver", 7.0, 55.0, decimals=0),
    _A("AST", "Aspartate aminotransferase", "U/L", "Liver", 8.0, 48.0, decimals=0),
    _A("ALP", "Alkaline phosphatase", "U/L", "Liver", 44.0, 147.0, decimals=0),
    _A("GGT", "Gamma-glutamyl transferase", "U/L", "Liver", 8.0, 61.0, 5.0, 36.0, decimals=0),
    _A("BILI", "Total bilirubin", "mg/dL", "Liver", 0.1, 1.2),
    _A("ALB", "Albumin", "g/dL", "Liver", 3.5, 5.0),
    _A("CRP", "C-reactive protein", "mg/L", "Inflammation", 0.0, 5.0),
    _A("ESR", "Erythrocyte sedimentation rate", "mm/hr", "Inflammation", 0.0, 15.0, 0.0, 20.0, decimals=0),
)}
MEASURED = tuple(c for c, a in ANALYTES.items() if not a.derived)
SEXES = ("F", "M")
MAX_VALUE = 100000.0
MIN_AGE, MAX_AGE = 18, 110      # adult ranges only
