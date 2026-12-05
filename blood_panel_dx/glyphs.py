# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""The pipeline's glyphs: ingest -> normalize -> flag -> pattern -> report.

NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. Synthetic data only.
"""
from __future__ import annotations

import math
from collections import deque
from typing import Any

from . import NON_AFFILIATION, NOTICE, NOTICE_FULL
from .analytes import ANALYTES
from .glyphnet import Glyph
from .rules import REFERENCES, RULES, match_rules

STATUS = ("below range", "within range", "above range")


def egfr_ckd_epi_2021(creat_mg_dl: float, age: int, sex: str) -> float:
    """CKD-EPI 2021 creatinine equation (race-free); public formula, Inker et al. NEJM 2021."""
    kappa, alpha = (0.7, -0.241) if sex == "F" else (0.9, -0.302)
    r = creat_mg_dl / kappa
    return 142.0 * min(r, 1.0) ** alpha * max(r, 1.0) ** -1.200 * 0.9938 ** age * (1.012 if sex == "F" else 1.0)


def _num(params: dict, key: str, default: float, lo: float, hi: float) -> float:
    v = params.get(key, default)
    if isinstance(v, bool) or not isinstance(v, (int, float)) or not lo <= v <= hi:
        raise ValueError(f"-{key} must be a number between {lo} and {hi}")
    return float(v)


class Ingest(Glyph):
    """Source: emits the visit loaded for this pass."""
    inputs = ()

    def __init__(self, params=None):
        super().__init__(params)
        self.current: dict | None = None

    def step(self, inputs):
        if self.current is None:
            raise RuntimeError("ingest has no visit loaded")
        return {"o": self.current}


class Normalize(Glyph):
    """Add derived values (transferrin saturation, eGFR) and resolve each reference range for the patient's sex."""

    def step(self, inputs):
        v = inputs["i"]
        vals = dict(v["values"])
        if vals.get("TIBC"):
            if "IRON" in vals:
                vals["TSAT"] = 100.0 * vals["IRON"] / vals["TIBC"]
        if vals.get("CREAT"):
            vals["EGFR"] = egfr_ckd_epi_2021(vals["CREAT"], v["age"], v["sex"])
        ranges = {c: ANALYTES[c].range_for(v["sex"]) for c in vals}
        return {"o": {**v, "values": vals, "ranges": ranges}}


class Flag(Glyph):
    """Compare each value with its range; ``-margin`` is the fraction of the range width treated as 'near an edge'."""

    def __init__(self, params=None):
        super().__init__(params)
        self.margin = _num(self.params, "margin", 0.10, 0.0, 0.5)

    def step(self, inputs):
        v = inputs["i"]
        flags = {}
        for code, val in v["values"].items():
            lo, hi = v["ranges"][code]
            pos = (val - lo) / (hi - lo)
            status = STATUS[0] if val < lo else STATUS[2] if val > hi else STATUS[1]
            flags[code] = {"value": val, "low": lo, "high": hi, "status": status, "pos": pos,
                           "near_edge": status == STATUS[1] and (pos < self.margin or pos > 1 - self.margin)}
        return {"o": {k: v[k] for k in ("patient", "age", "sex", "date")} | {"flags": flags}}


class Pattern(Glyph):
    """Apply the transparent rule table to the flagged panel."""

    def step(self, inputs):
        return {"o": match_rules(inputs["i"]["flags"])}


class Report(Glyph):
    """Sink: collect one record per visit (bounded)."""
    inputs = ("flags", "matches")
    outputs = ()

    def __init__(self, params=None):
        super().__init__(params)
        self.records: deque = deque(maxlen=int(_num(self.params, "maxlen", 2000, 1, 20000)))

    def step(self, inputs):
        f, m = inputs["flags"], inputs["matches"]
        counts = {s: 0 for s in STATUS}
        for a in f["flags"].values():
            counts[a["status"]] += 1
        self.records.append({"patient": f["patient"], "age": f["age"], "sex": f["sex"], "date": f["date"],
                             "flags": f["flags"], "counts": counts, "matches": m})
        return {}

    def snapshot(self) -> dict:
        patients: dict[str, list] = {}
        for r in self.records:
            patients.setdefault(r["patient"], []).append(r)
        return {
            "notice": NOTICE_FULL, "non_affiliation": NON_AFFILIATION,
            "analytes": {c: {"name": a.name, "unit": a.unit, "group": a.group, "decimals": a.decimals,
                             "derived": a.derived} for c, a in ANALYTES.items()},
            "rules": {r.id: {"label": r.label, "family": r.family} for r in RULES},
            "references": REFERENCES, "patients": patients,
        }


GLYPHS: dict[str, type[Glyph]] = {"ingest": Ingest, "normalize": Normalize, "flag": Flag,
                                  "pattern": Pattern, "report": Report}
