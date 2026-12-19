# cantata-blood-panel-dx-demo

> ## NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.
>
> It never states a
> diagnosis and gives no treatment advice. All patients here are **fictional** and all values are **made up**.
> **Never enter real patient data.**

Copyright 2026 Roy Woods. Licensed under [Apache-2.0](LICENSE) (see [NOTICE](NOTICE)).
Not affiliated with or endorsed by Khoros, Khoral Research, or any laboratory, medical-device or healthcare vendor.

An educational example of **diagnosis-style reasoning done transparently**. A small glyph pipeline reads a
synthetic blood panel, compares each value with an illustrative reference range, and applies a
**rule table** that maps out-of-range *patterns* to **candidate** conditions. Every result is worded
"Pattern consistent with ..." and shows the rule that fired, the values that supported it, which expected
tests were not measured, the limitations of that rule, and its public sources.

It is a sibling of [cantata-blood-panel-demo](https://github.com/woodrobuda/cantata-blood-panel-demo) (a simpler
flag-and-trend viewer). This repository is separate and self-contained: standard library only, no network
access at runtime, no third-party dependencies.

![Viewer screenshot (synthetic patient)](docs/screenshot.png)

## Pipeline

```
ingest -> normalize -> flag -> pattern -> report
                      |                    ^
                      +--------------------+   (flags also go straight to report)
```

| Glyph | What it does |
|---|---|
| `ingest` | Emits one synthetic visit per pass |
| `normalize` | Adds derived values (transferrin saturation; eGFR by the public CKD-EPI 2021 equation) and resolves each reference range for the patient's sex |
| `flag` | Marks every value below / within / above its range, plus a "near edge" hint |
| `pattern` | Applies the transparent rule table (`blood_panel_dx/rules.py`) |
| `report` | Collects records for the viewer, text, Markdown and JSON reports |

The network is a saved text file, `blood_panel_dx/data/pipeline.gnet`, run by a ~100-line engine written for this repo
(`blood_panel_dx/glyphnet.py`).

## Candidate-pattern rules (17)

| Rule | Family | Wording |
|---|---|---|
| `R-ANEM-IDA` | Anemia | Pattern consistent with iron-deficiency anemia |
| `R-ANEM-MACRO` | Anemia | Pattern consistent with macrocytic anemia (large red cells) |
| `R-ANEM-ACD` | Anemia | Pattern consistent with anemia of chronic disease or inflammation |
| `R-ANEM-NORMO` | Anemia | Pattern consistent with normocytic anemia (nonspecific) |
| `R-THY-HYPO` | Thyroid | Pattern consistent with underactive thyroid (hypothyroid pattern: high TSH with low free T4) |
| `R-THY-SUBHYPO` | Thyroid | Pattern consistent with mildly underactive thyroid (subclinical hypothyroid pattern: high TSH, free T4 within range) |
| `R-THY-HYPER` | Thyroid | Pattern consistent with overactive thyroid (hyperthyroid pattern: low TSH with high free T4) |
| `R-THY-SUBHYPER` | Thyroid | Pattern consistent with mildly overactive thyroid (subclinical hyperthyroid pattern: low TSH, free T4 within range) |
| `R-GLU-DM` | Glucose | Pattern consistent with diabetes (A1c or fasting glucose in the diabetes range) |
| `R-GLU-PRE` | Glucose | Pattern consistent with prediabetes (A1c or fasting glucose in the prediabetes range) |
| `R-KID-LOWGFR` | Kidney | Pattern consistent with reduced kidney filtration (low estimated GFR) |
| `R-LIV-HEPATO` | Liver | Pattern consistent with a hepatocellular liver-enzyme pattern (ALT/AST elevated, ALP not elevated) |
| `R-LIV-CHOLEST` | Liver | Pattern consistent with a cholestatic liver-enzyme pattern (ALP and GGT elevated) |
| `R-LIV-MIXED` | Liver | Pattern consistent with a mixed liver-enzyme pattern (ALT/AST and ALP elevated) |
| `R-INF-NEUTRO` | Infection / inflammation | Pattern consistent with a neutrophil-predominant white-cell pattern (seen with bacterial infection and other acute inflammation) |
| `R-INF-LYMPHO` | Infection / inflammation | Pattern consistent with a lymphocyte-predominant white-cell pattern (seen with some viral infections among other causes) |
| `R-INF-INFLAM` | Infection / inflammation | Pattern consistent with nonspecific inflammation (raised CRP and/or ESR) |

Full criteria, limitations and sources for each rule: [docs/RULES.md](docs/RULES.md) (generated from the code).
A rule fires when all *required* criteria hold and at least one *any-of* criterion holds; *supporting* criteria
are reported as extra evidence and never block a rule. Some rules are hidden when a more specific one fires.

## What it deliberately does not do

* It never says "you have ..." or "diagnosed with ...", and never suggests a medicine, supplement, dose or treatment.
* It ignores symptoms, history, medications, pregnancy, age-specific ranges and repeat measurements, all of which matter in real care.
* It makes no probability or risk estimate, and none of its output has been clinically validated.

## Run

Python 3.11 or newer; no dependencies to run.

```bash
python3 -m venv .venv
.venv/bin/pip install -e ".[test]"

.venv/bin/python -m blood_panel_dx                          # text report, then viewer at http://127.0.0.1:8767/
.venv/bin/python -m blood_panel_dx --no-server              # text report only
.venv/bin/python -m blood_panel_dx --patient SYNTH-IDA --no-server
.venv/bin/python -m blood_panel_dx --format markdown --patient SYNTH-GLU --visit 2026-09-22
.venv/bin/python -m blood_panel_dx --format json
.venv/bin/python -m blood_panel_dx --csv my_synthetic.csv   # your own SYNTHETIC data
.venv/bin/python -m pytest -q
```

## Rust port

Python remains the reference. The Rust workspace in `rust/` implements the same pipeline, reports and viewer.

```bash
cargo test --manifest-path rust/Cargo.toml --workspace
cargo run --manifest-path rust/Cargo.toml -p blood_panel_dx-cli -- --no-server
cargo run --manifest-path rust/Cargo.toml -p parity
```

The optional advisory layer is off unless you build with `--features ai` and set `BLOOD_PANEL_DX_AI=on`. See `docs/USER_MANUAL.md` and `docs/PARITY_REPORT.md`.

CSV format (one row per value): `patient_id,age,sex,visit_date,analyte,value`; `sex` is `F` or `M`, age 18-110,
ISO dates, analyte codes from `blood_panel_dx/analytes.py`. Input is validated and size-capped.

## Documentation

* [User manual](docs/USER_MANUAL.md) ([.docx](docs/USER_MANUAL.docx)): roles, workflows, use cases
* [Developer specification](docs/DEVELOPER_SPEC.md)
* [Parity report](docs/PARITY_REPORT.md)
* [Rules](docs/RULES.md) and [public references](docs/REFERENCES.md)
* [Security notes](SECURITY.md)

## Synthetic data

`blood_panel_dx/data/synthetic_panels.csv` holds 14 fictional patients (`SYNTH-*`, 17 visits), one archetype per
pattern, generated with a fixed seed by `scripts/generate_fixtures.py`. They do not resemble any real person.

## NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.
