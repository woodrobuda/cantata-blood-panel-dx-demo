# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""Regenerate blood_panel_dx/data/synthetic_panels.csv (deterministic; every number is made up).

Patients are FICTIONAL archetypes (ids SYNTH-*), one per candidate pattern. Dates are arbitrary.
No real person's data was used or consulted.
"""
import csv
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from blood_panel_dx.analytes import ANALYTES, MEASURED  # noqa: E402

OUT = Path(__file__).resolve().parents[1] / "blood_panel_dx" / "data" / "synthetic_panels.csv"

BASE = {  # (male, female) mid-range values
    "WBC": (6.8, 6.8), "ANC": (4.0, 4.0), "ALC": (2.0, 2.0), "RBC": (5.0, 4.5), "HGB": (15.0, 13.5),
    "HCT": (45.0, 40.0), "MCV": (90.0, 90.0), "RDW": (13.0, 13.0), "PLT": (250.0, 250.0),
    "FERRITIN": (120.0, 70.0), "IRON": (100.0, 90.0), "TIBC": (330.0, 330.0), "B12": (500.0, 500.0),
    "FOLATE": (9.0, 9.0), "TSH": (2.0, 2.0), "FT4": (1.2, 1.2), "GLU": (88.0, 88.0), "A1C": (5.2, 5.2),
    "BUN": (14.0, 14.0), "CREAT": (1.0, 0.8), "ALT": (25.0, 25.0), "AST": (24.0, 24.0), "ALP": (80.0, 80.0),
    "GGT": (25.0, 18.0), "BILI": (0.7, 0.7), "ALB": (4.3, 4.3), "CRP": (1.5, 1.5), "ESR": (6.0, 10.0),
}
assert set(BASE) == set(MEASURED)

# id -> (age, sex, [(visit date, overrides), ...])
PATIENTS = {
    "SYNTH-NORMAL": (41, "F", [("2026-01-12", {})]),
    "SYNTH-IDA": (34, "F", [("2026-02-03", {"HGB": 9.8, "HCT": 31.0, "RBC": 4.0, "MCV": 71.0, "RDW": 17.2,
                                              "FERRITIN": 5.0, "IRON": 28.0, "TIBC": 460.0})]),
    "SYNTH-MACRO": (63, "M", [("2026-02-10", {"HGB": 11.9, "HCT": 36.0, "RBC": 3.5, "MCV": 110.0, "RDW": 15.5, "B12": 150.0})]),
    "SYNTH-ACD": (58, "F", [("2026-02-17", {"HGB": 10.6, "HCT": 33.0, "RBC": 3.8, "FERRITIN": 280.0, "IRON": 38.0,
                                             "TIBC": 240.0, "CRP": 28.0, "ESR": 55.0})]),
    "SYNTH-NORMO": (70, "M", [("2026-03-02", {"HGB": 12.2, "HCT": 37.0, "RBC": 4.1})]),
    "SYNTH-HYPO": (52, "F", [("2026-03-09", {"TSH": 6.4, "FT4": 1.1}), ("2026-09-08", {"TSH": 9.8, "FT4": 0.6})]),
    "SYNTH-HYPER": (47, "M", [("2026-03-16", {"TSH": 0.2, "FT4": 1.3}), ("2026-09-15", {"TSH": 0.02, "FT4": 2.6})]),
    "SYNTH-GLU": (55, "M", [("2026-03-23", {"A1C": 6.0, "GLU": 108.0}), ("2026-09-22", {"A1C": 6.8, "GLU": 131.0})]),
    "SYNTH-KID": (72, "M", [("2026-04-06", {"CREAT": 2.1, "BUN": 38.0})]),
    "SYNTH-HEP": (45, "F", [("2026-04-13", {"ALT": 210.0, "AST": 160.0, "GGT": 30.0})]),
    "SYNTH-CHOL": (66, "M", [("2026-04-20", {"ALP": 320.0, "GGT": 240.0, "BILI": 2.4})]),
    "SYNTH-MIXED": (50, "M", [("2026-04-27", {"ALT": 140.0, "AST": 110.0, "ALP": 260.0, "GGT": 45.0})]),
    "SYNTH-INFB": (38, "M", [("2026-05-04", {"WBC": 16.8, "ANC": 13.9, "ALC": 1.9, "CRP": 96.0, "ESR": 38.0})]),
    "SYNTH-INFV": (29, "F", [("2026-05-11", {"WBC": 10.8, "ANC": 3.0, "ALC": 5.4, "CRP": 12.0})]),
}


def main() -> None:
    rng = random.Random(20260105)
    rows = []
    for pid, (age, sex, visits) in PATIENTS.items():
        for d, over in visits:
            for code in MEASURED:
                base = BASE[code][0 if sex == "M" else 1]
                v = over[code] if code in over else base * (1 + rng.uniform(-0.03, 0.03))
                rows.append((pid, age, sex, d, code, f"{v:.{ANALYTES[code].decimals}f}"))
    with OUT.open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(["patient_id", "age", "sex", "visit_date", "analyte", "value"])
        w.writerows(rows)
    print(f"wrote {len(rows)} rows -> {OUT}")


if __name__ == "__main__":
    main()
