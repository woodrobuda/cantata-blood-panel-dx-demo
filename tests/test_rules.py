# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
import pytest

from blood_panel_dx.analytes import ANALYTES
from blood_panel_dx.glyphs import egfr_ckd_epi_2021
from blood_panel_dx.panels import load_panels
from blood_panel_dx.rules import RULES, Cond, evaluate, match_rules
from blood_panel_dx.runtime import Pipeline


def run():
    p = Pipeline(); p.run(load_panels("sample")); return p.report.snapshot()


def fired(snap, pid, idx=-1):
    return [m["rule_id"] for m in snap["patients"][pid][idx]["matches"]]


EXPECT = {
    "SYNTH-NORMAL": [[]], "SYNTH-IDA": [["R-ANEM-IDA"]], "SYNTH-MACRO": [["R-ANEM-MACRO"]],
    "SYNTH-ACD": [["R-ANEM-ACD", "R-INF-INFLAM"]], "SYNTH-NORMO": [["R-ANEM-NORMO"]],
    "SYNTH-HYPO": [["R-THY-SUBHYPO"], ["R-THY-HYPO"]], "SYNTH-HYPER": [["R-THY-SUBHYPER"], ["R-THY-HYPER"]],
    "SYNTH-GLU": [["R-GLU-PRE"], ["R-GLU-DM"]], "SYNTH-KID": [["R-KID-LOWGFR"]],
    "SYNTH-HEP": [["R-LIV-HEPATO"]], "SYNTH-CHOL": [["R-LIV-CHOLEST"]], "SYNTH-MIXED": [["R-LIV-MIXED"]],
    "SYNTH-INFB": [["R-INF-NEUTRO"]], "SYNTH-INFV": [["R-INF-LYMPHO", "R-INF-INFLAM"]],
}


def test_each_synthetic_patient_fires_exactly_the_expected_rules():
    snap = run()
    assert set(snap["patients"]) == set(EXPECT)
    for pid, per_visit in EXPECT.items():
        assert [[m["rule_id"] for m in r["matches"]] for r in snap["patients"][pid]] == per_visit, pid


def test_every_rule_is_exercised_by_the_sample_data():
    snap = run()
    seen = {m["rule_id"] for recs in snap["patients"].values() for r in recs for m in r["matches"]}
    assert seen == {r.id for r in RULES} and len(RULES) == 17


def test_evidence_is_transparent():
    m = run()["patients"]["SYNTH-IDA"][0]["matches"][0]
    assert m["wording"].startswith("Pattern consistent with iron-deficiency anemia")
    codes = {c["code"] for c in m["required"] + m["any_of"] + m["supporting"]}
    assert {"HGB", "MCV", "FERRITIN", "TSAT", "RDW", "IRON", "TIBC"} == codes
    assert all("value" in c for c in m["required"] + m["any_of"])
    assert m["supporting_met"] == m["supporting_total"] == 3 and m["limitations"] and m["refs"]


def flags(**v):  # tiny helper building a flag dict with status from explicit tuples (value, status)
    return {k: {"value": x, "low": 0, "high": 1, "status": s} for k, (x, s) in v.items()}


B, W, A = "below range", "within range", "above range"


def test_suppression_and_missing_data():
    f = flags(HGB=(9, B), MCV=(90, W), FERRITIN=(100, W), CRP=(30, A))
    assert [m["rule_id"] for m in match_rules(f)] == ["R-ANEM-ACD", "R-INF-INFLAM"]   # NORMO hidden by ACD
    assert [m["rule_id"] for m in match_rules(flags(HGB=(9, B), MCV=(90, W)))] == ["R-ANEM-NORMO"]
    # a missing analyte never satisfies a criterion, and is reported
    ida = evaluate(RULES[0], flags(HGB=(9, B), MCV=(70, B), FERRITIN=(4, B)))
    assert ida and set(ida["not_measured"]) == {"TSAT", "RDW", "IRON", "TIBC"}
    assert match_rules(flags(HGB=(9, B))) == []


def test_boundaries_are_inclusive_where_stated():
    snap = lambda a1c, glu: flags(A1C=(a1c, A if a1c > 5.6 else W), GLU=(glu, W))
    ids = lambda f: [m["rule_id"] for m in match_rules(f)]
    assert ids(snap(6.5, 90)) == ["R-GLU-DM"] and ids(snap(6.4, 90)) == ["R-GLU-PRE"]
    assert ids(snap(5.7, 90)) == ["R-GLU-PRE"] and ids(snap(5.6, 90)) == []
    assert ids(flags(GLU=(126, A))) == ["R-GLU-DM"] and ids(flags(GLU=(125, A))) == ["R-GLU-PRE"]
    assert ids(flags(GLU=(100, A))) == ["R-GLU-PRE"] and ids(flags(GLU=(99, W))) == []
    assert ids(flags(EGFR=(60, W))) == [] and ids(flags(EGFR=(59.9, B))) == ["R-KID-LOWGFR"]


def test_cond_validation():
    with pytest.raises(ValueError):
        Cond("NOPE", "low")
    with pytest.raises(ValueError):
        Cond("HGB", "ge")                 # threshold required
    with pytest.raises(ValueError):
        Cond("HGB", "low", 3.0)           # threshold not allowed
    with pytest.raises(ValueError):
        Cond("HGB", "maybe")


def test_rule_table_is_well_formed():
    ids = [r.id for r in RULES]
    assert len(set(ids)) == len(ids)
    for r in RULES:
        assert r.required or r.any_of
        assert all(s in ids for s in r.suppressed_by) and r.refs and r.limitations
        assert all(c.code in ANALYTES for c in r.required + r.any_of + r.supporting)


def test_egfr_ckd_epi_2021_reference_points():
    # Hand-computed from the published equation.
    assert egfr_ckd_epi_2021(1.0, 50, "M") == pytest.approx(91.0, abs=1.0)
    assert egfr_ckd_epi_2021(0.8, 50, "F") == pytest.approx(90.3, abs=1.0)
    assert egfr_ckd_epi_2021(2.1, 72, "M") == pytest.approx(32.8, abs=0.5)
    assert egfr_ckd_epi_2021(1.5, 50, "M") < egfr_ckd_epi_2021(1.0, 50, "M")


def test_derived_values_and_sex_specific_ranges():
    snap = run()
    ida = snap["patients"]["SYNTH-IDA"][0]["flags"]
    assert ida["TSAT"]["value"] == pytest.approx(100 * 28 / 460) and ida["TSAT"]["status"] == B
    f = snap["patients"]["SYNTH-NORMAL"][0]["flags"]
    assert (f["HGB"]["low"], f["HGB"]["high"]) == (12.0, 15.5)           # female range
    assert (snap["patients"]["SYNTH-MACRO"][0]["flags"]["HGB"]["low"]) == 13.5   # male range
