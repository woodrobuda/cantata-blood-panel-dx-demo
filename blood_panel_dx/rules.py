# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""Transparent rule table: out-of-range patterns -> CANDIDATE conditions.

Each rule is plain data.  A rule *fires* when every ``required`` criterion holds and, if
``any_of`` is given, at least one of those holds.  ``supporting`` criteria never block a rule;
they are reported so the reader can see how many extra pieces of evidence line up.
A rule listed in ``suppressed_by`` is not shown when one of those rules fired.

Output wording is always "pattern consistent with ..." and never a diagnosis.  See
docs/REFERENCES.md for the public sources behind the thresholds.  NOT MEDICAL ADVICE.
"""
from __future__ import annotations

from dataclasses import dataclass, field

from .analytes import ANALYTES

OPS = ("low", "high", "normal", "not_low", "not_high", "ge", "gt", "le", "lt")
_TXT = {"low": "below range", "high": "above range", "normal": "within range",
        "not_low": "not below range", "not_high": "not above range"}
_SYM = {"ge": ">=", "gt": ">", "le": "<=", "lt": "<"}


@dataclass(frozen=True)
class Cond:
    code: str
    op: str
    value: float | None = None

    def __post_init__(self):
        if self.code not in ANALYTES or self.op not in OPS or ((self.op in _SYM) != (self.value is not None)):
            raise ValueError(f"bad criterion {self}")

    def text(self) -> str:
        a = ANALYTES[self.code]
        return f"{a.name} {_TXT[self.op] if self.op in _TXT else f'{_SYM[self.op]} {self.value:g} {a.unit}'}"

    def holds(self, flag: dict | None) -> bool | None:
        """True / False, or None when the analyte was not measured."""
        if flag is None:
            return None
        s, v = flag["status"], flag["value"]
        if self.op == "low":
            return s == "below range"
        if self.op == "high":
            return s == "above range"
        if self.op == "normal":
            return s == "within range"
        if self.op == "not_low":
            return s != "below range"
        if self.op == "not_high":
            return s != "above range"
        return {"ge": v >= self.value, "gt": v > self.value, "le": v <= self.value, "lt": v < self.value}[self.op]


@dataclass(frozen=True)
class Rule:
    id: str
    family: str
    label: str                       # completes "Pattern consistent with ..."
    required: tuple[Cond, ...]
    any_of: tuple[Cond, ...] = ()
    supporting: tuple[Cond, ...] = ()
    suppressed_by: tuple[str, ...] = ()
    limitations: str = ""
    refs: tuple[str, ...] = ()


C = Cond
RULES: tuple[Rule, ...] = (
    Rule("R-ANEM-IDA", "Anemia", "iron-deficiency anemia",
         (C("HGB", "low"), C("MCV", "low")), (C("FERRITIN", "low"), C("TSAT", "low")),
         (C("RDW", "high"), C("IRON", "low"), C("TIBC", "high")),
         limitations="Other causes of small red cells (for example thalassemia traits) can look similar; ferritin also rises with inflammation.",
         refs=("WHO-HB-2011", "AGA-IDA-2020", "MEDLINEPLUS")),
    Rule("R-ANEM-MACRO", "Anemia", "macrocytic anemia (large red cells)",
         (C("HGB", "low"), C("MCV", "high")), (),
         (C("B12", "low"), C("FOLATE", "low"), C("RDW", "high")),
         limitations="Large red cells have many possible causes, including medications, alcohol, liver and thyroid conditions.",
         refs=("WHO-HB-2011", "MEDLINEPLUS")),
    Rule("R-ANEM-ACD", "Anemia", "anemia of chronic disease or inflammation",
         (C("HGB", "low"), C("MCV", "not_high"), C("FERRITIN", "not_low")), (C("CRP", "high"), C("ESR", "high")),
         (C("IRON", "low"), C("TSAT", "low"), C("TIBC", "low")),
         limitations="Iron deficiency can coexist with inflammation and is hard to separate using these tests alone.",
         refs=("WHO-HB-2011", "MEDLINEPLUS")),
    Rule("R-ANEM-NORMO", "Anemia", "normocytic anemia (nonspecific)",
         (C("HGB", "low"), C("MCV", "normal")), (), (),
         suppressed_by=("R-ANEM-ACD",),
         limitations="A nonspecific pattern with many possible causes.",
         refs=("WHO-HB-2011", "MEDLINEPLUS")),
    Rule("R-THY-HYPO", "Thyroid", "underactive thyroid (hypothyroid pattern: high TSH with low free T4)",
         (C("TSH", "high"), C("FT4", "low")), (), (),
         limitations="Acute illness and some medications can shift thyroid tests temporarily.",
         refs=("ATA-HYPO-2014", "MEDLINEPLUS")),
    Rule("R-THY-SUBHYPO", "Thyroid", "mildly underactive thyroid (subclinical hypothyroid pattern: high TSH, free T4 within range)",
         (C("TSH", "high"), C("FT4", "normal")), (), (),
         limitations="Often needs repeat testing before it means anything.",
         refs=("ATA-HYPO-2014", "MEDLINEPLUS")),
    Rule("R-THY-HYPER", "Thyroid", "overactive thyroid (hyperthyroid pattern: low TSH with high free T4)",
         (C("TSH", "low"), C("FT4", "high")), (), (),
         limitations="Acute illness and some medications can shift thyroid tests temporarily.",
         refs=("ATA-HYPER-2016", "MEDLINEPLUS")),
    Rule("R-THY-SUBHYPER", "Thyroid", "mildly overactive thyroid (subclinical hyperthyroid pattern: low TSH, free T4 within range)",
         (C("TSH", "low"), C("FT4", "normal")), (), (),
         limitations="Often needs repeat testing before it means anything.",
         refs=("ATA-HYPER-2016", "MEDLINEPLUS")),
    Rule("R-GLU-DM", "Glucose", "diabetes (A1c or fasting glucose in the diabetes range)",
         (), (C("A1C", "ge", 6.5), C("GLU", "ge", 126.0)), (),
         limitations="Standards call for confirmation with a repeat test; one panel cannot establish this, and fasting status is assumed.",
         refs=("ADA-SOC",)),
    Rule("R-GLU-PRE", "Glucose", "prediabetes (A1c or fasting glucose in the prediabetes range)",
         (), (C("A1C", "ge", 5.7), C("GLU", "ge", 100.0)), (),
         suppressed_by=("R-GLU-DM",),
         limitations="Fasting status is assumed; repeat testing is usual.",
         refs=("ADA-SOC",)),
    Rule("R-KID-LOWGFR", "Kidney", "reduced kidney filtration (low estimated GFR)",
         (C("EGFR", "lt", 60.0),), (),
         (C("CREAT", "high"), C("BUN", "high")),
         limitations="Chronic kidney disease requires reduced function persisting 3 months or more plus other markers; this tool sees one time point. Muscle mass, diet and hydration affect creatinine.",
         refs=("KDIGO-CKD-2012", "CKDEPI-2021")),
    Rule("R-LIV-HEPATO", "Liver", "a hepatocellular liver-enzyme pattern (ALT/AST elevated, ALP not elevated)",
         (C("ALP", "not_high"),), (C("ALT", "high"), C("AST", "high")),
         (C("ALT", "high"), C("AST", "high"), C("BILI", "high")),
         limitations="Enzyme elevations are nonspecific; muscle injury, medications, alcohol and many other factors can contribute.",
         refs=("ACG-LIVER-2017", "MEDLINEPLUS")),
    Rule("R-LIV-CHOLEST", "Liver", "a cholestatic liver-enzyme pattern (ALP and GGT elevated)",
         (C("ALP", "high"), C("GGT", "high")), (),
         (C("BILI", "high"),),
         limitations="ALP also rises with bone conditions and pregnancy; GGT helps separate liver from bone sources.",
         refs=("ACG-LIVER-2017", "MEDLINEPLUS")),
    Rule("R-LIV-MIXED", "Liver", "a mixed liver-enzyme pattern (ALT/AST and ALP elevated)",
         (C("ALP", "high"),), (C("ALT", "high"), C("AST", "high")),
         (C("GGT", "high"), C("BILI", "high")),
         limitations="Enzyme elevations are nonspecific and have many possible causes.",
         refs=("ACG-LIVER-2017", "MEDLINEPLUS")),
    Rule("R-INF-NEUTRO", "Infection / inflammation", "a neutrophil-predominant white-cell pattern (seen with bacterial infection and other acute inflammation)",
         (C("WBC", "high"), C("ANC", "high")), (),
         (C("CRP", "high"), C("ESR", "high")),
         limitations="Steroids, stress and smoking also raise neutrophils.",
         refs=("MEDLINEPLUS",)),
    Rule("R-INF-LYMPHO", "Infection / inflammation", "a lymphocyte-predominant white-cell pattern (seen with some viral infections among other causes)",
         (C("ALC", "high"), C("ANC", "not_high")), (),
         (C("WBC", "high"), C("CRP", "high")),
         limitations="Many causes, including recovery from other illnesses.",
         refs=("MEDLINEPLUS",)),
    Rule("R-INF-INFLAM", "Infection / inflammation", "nonspecific inflammation (raised CRP and/or ESR)",
         (), (C("CRP", "high"), C("ESR", "high")), (),
         suppressed_by=("R-INF-NEUTRO",),
         limitations="Raised markers say that something is going on, not what; age, obesity and many conditions affect them.",
         refs=("MEDLINEPLUS",)),
)
RULES_BY_ID = {r.id: r for r in RULES}
assert len(RULES_BY_ID) == len(RULES)

REFERENCES = {
    "WHO-HB-2011": "WHO. Haemoglobin concentrations for the diagnosis of anaemia and assessment of severity. WHO/NMH/NHD/MNM/11.1 (2011). https://www.who.int/publications/i/item/WHO-NMH-NHD-MNM-11.1",
    "AGA-IDA-2020": "Ko CW, et al. AGA Clinical Practice Guidelines on the Gastrointestinal Evaluation of Iron Deficiency Anemia. Gastroenterology 2020;159:1085-1094.",
    "ADA-SOC": "American Diabetes Association. Standards of Care in Diabetes, section on Diagnosis and Classification of Diabetes (current edition). Diabetes Care. https://diabetesjournals.org/care",
    "KDIGO-CKD-2012": "KDIGO 2012 Clinical Practice Guideline for the Evaluation and Management of Chronic Kidney Disease. Kidney Int Suppl 2013;3:1-150.",
    "CKDEPI-2021": "Inker LA, et al. New Creatinine- and Cystatin C-Based Equations to Estimate GFR without Race. N Engl J Med 2021;385:1737-1749. doi:10.1056/NEJMoa2102953",
    "ATA-HYPO-2014": "Jonklaas J, et al. Guidelines for the Treatment of Hypothyroidism (American Thyroid Association). Thyroid 2014;24:1670-1751. (Used only for how the TSH / free T4 pattern is described.)",
    "ATA-HYPER-2016": "Ross DS, et al. 2016 American Thyroid Association Guidelines for Diagnosis and Management of Hyperthyroidism. Thyroid 2016;26:1343-1421. (Used only for how the TSH / free T4 pattern is described.)",
    "ACG-LIVER-2017": "Kwo PY, Cohen SM, Lim JK. ACG Clinical Guideline: Evaluation of Abnormal Liver Chemistries. Am J Gastroenterol 2017;112:18-35.",
    "MEDLINEPLUS": "MedlinePlus (U.S. National Library of Medicine) Lab Tests pages: general descriptions and typical adult reference ranges. https://medlineplus.gov/lab-tests/",
}
for _r in RULES:
    for _ref in _r.refs:
        assert _ref in REFERENCES, _ref


def evaluate(rule: Rule, flags: dict[str, dict]) -> dict | None:
    """Return an evidence record when the rule fires, else None."""
    def show(c: Cond):
        f = flags.get(c.code)
        held = c.holds(f)
        rec = {"criterion": c.text(), "code": c.code, "met": held}
        if f is not None:
            rec.update(value=f["value"], low=f["low"], high=f["high"], status=f["status"])
        return rec
    req = [show(c) for c in rule.required]
    anyo = [show(c) for c in rule.any_of]
    sup = [show(c) for c in rule.supporting]
    if not all(r["met"] is True for r in req):
        return None
    if rule.any_of and not any(r["met"] is True for r in anyo):
        return None
    return {
        "rule_id": rule.id, "family": rule.family, "label": rule.label,
        "wording": f"Pattern consistent with {rule.label}. Consider discussing these results with a licensed clinician.",
        "required": req, "any_of": anyo, "supporting": sup,
        "supporting_met": sum(1 for s in sup if s["met"] is True), "supporting_total": len(sup),
        "not_measured": sorted({r["code"] for r in req + anyo + sup if r["met"] is None}),
        "limitations": rule.limitations, "refs": list(rule.refs),
    }


def match_rules(flags: dict[str, dict]) -> list[dict]:
    fired = {r.id: evaluate(r, flags) for r in RULES}
    return [m for r in RULES if (m := fired[r.id]) and not any(fired.get(s) for s in r.suppressed_by)]


def rules_markdown() -> str:
    """Render docs/RULES.md from the rule table (a test keeps the committed file in sync)."""
    from . import NOTICE_FULL
    out = ["# Candidate-pattern rules", "", f"> **{NOTICE_FULL}**", "",
           "Generated from `blood_panel_dx/rules.py` by `python scripts/gen_rules_doc.py`. Do not edit by hand.", "",
           "A rule fires when **all** *Required* criteria hold and, if present, **at least one** *Any of* criterion holds. "
           "*Supporting* criteria never block a rule; they are shown as extra evidence. "
           "Every result is worded \"Pattern consistent with ...\" and is a prompt for a conversation with a licensed clinician, never a diagnosis.", ""]
    for r in RULES:
        out += [f"## {r.id}: {r.label}", "", f"*Family:* {r.family}", ""]
        out += ["*Required:* " + ("; ".join(c.text() for c in r.required) or "(none)"),
                "", "*Any of:* " + (" **or** ".join(c.text() for c in r.any_of) or "(none)"),
                "", "*Supporting:* " + ("; ".join(c.text() for c in r.supporting) or "(none)")]
        if r.suppressed_by:
            out += ["", "*Hidden when these also fire:* " + ", ".join(r.suppressed_by)]
        out += ["", f"*Limitations:* {r.limitations}", "", "*Sources:* " + ", ".join(r.refs), ""]
    out += ["## Sources", ""] + [f"* **{k}**: {v}" for k, v in REFERENCES.items()] + [""]
    return "\n".join(out)
