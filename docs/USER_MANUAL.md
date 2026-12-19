# User manual: cantata-blood-panel-dx-demo

**NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.**

Not affiliated with or endorsed by Khoros, Khoral Research, or any laboratory, medical-device or healthcare vendor.

Copyright 2026 Roy Woods. Apache License 2.0.

## 1. What this is

A teaching program that shows how a *rule-based* system can move from lab numbers to **candidate patterns**
in a transparent way. You can see every step: the reference range used, which values are out of range, which rule
fired, which values supported it, and what the rule cannot tell you.

It uses **fictional patients with made-up values**. It is not a clinical tool and does not diagnose anything.
Its output is always worded "Pattern consistent with ..." and is a prompt to talk to a licensed clinician,
never a conclusion.

## 2. Installing and starting

You need Python 3.11 or newer. There are no other dependencies.

1. Download or clone the repository.
2. `python3 -m venv .venv`
3. `.venv/bin/pip install -e ".[test]"`
4. `.venv/bin/python -m blood_panel_dx` prints a text report of all fictional patients and starts the viewer at
   `http://127.0.0.1:8767/` (only reachable from your own computer). Press Ctrl-C to stop.

Useful options:

| Option | Meaning |
|---|---|
| `--no-server` | print the report and exit |
| `--patient SYNTH-IDA` | only that patient |
| `--visit 2026-09-22` | only that visit date |
| `--format text|markdown|json` | report format (text is default) |
| `--csv FILE` | your own **synthetic** panel file (see section 6) |
| `--port N` | viewer port |

### Rust port

The same program is also available as a Rust binary. Python remains the reference implementation.

```bash
cargo build --manifest-path rust/Cargo.toml --release
./rust/target/release/blood_panel_dx --no-server
./rust/target/release/blood_panel_dx
```

The Rust CLI accepts the same flags as `python -m blood_panel_dx`. The viewer still serves the same `static/` HTML, CSS and JavaScript. Rule wording, report text and the educational notice are unchanged.

## 3. Reading the viewer

* **Red banner (top of every page, repeated in the footer)**: the notice. It is never hidden.
* **Patient and Visit selectors**: choose a fictional patient and visit date. Some patients have two visits to show how a
  pattern can change from "mild" to "overt" wording.
* **Summary line**: how many values are below, within and above their illustrative reference range.
* **Candidate patterns**: one card per rule that fired.
  * The headline "Pattern consistent with ..." is the rule's wording.
  * **Required criteria**: all must hold for the rule to fire. **At least one of**: any one must hold.
    **Supporting criteria**: extra evidence; the card says how many are also present. Each line shows this visit's value, the range, and met / not met.
  * **Not measured**: tests the rule would have liked to see but the panel did not include.
  * **Limitations**: why this pattern is not a conclusion.
  * **Public sources**: expandable list of the general references behind the rule.
* **Panel table**: every analyte with a range bar (shaded band = range, dot = value), status in words, and "near edge" hints.
* **report.md / report.txt links**: the same analysis for the selected patient as a Markdown or text report. The notice is at the top and bottom.

## 4. Roles and workflows

### 4.1 Educator or workshop leader
*Goal: show how rule-based reasoning works and why it is limited.*
1. Open the viewer and select `SYNTH-IDA`. Read the card aloud: required criteria (low hemoglobin, small red cells),
   one-of criteria (low ferritin or transferrin saturation), supporting criteria.
2. Select `SYNTH-ACD`. Note that two cards appear (anemia of chronic disease or inflammation, and nonspecific inflammation) and that the limitation text warns that iron deficiency can coexist.
3. Select `SYNTH-HYPO` and switch between its two visits: the same rule family gives "mildly underactive" then "underactive" wording.
4. Select `SYNTH-NORMAL`: no pattern matches, and the page says this tells you nothing about health.
5. Discussion prompts: What information is missing from a lab panel alone? Why must a rule never be the last word?

### 4.2 Student (health informatics, data science, medical education)
*Goal: understand the logic and test your own hypotheses.*
1. Read `docs/RULES.md` to see all 17 rules in plain language.
2. Copy the sample CSV, change a value (for example set ferritin to a normal number for `SYNTH-IDA`), run with `--csv`, and see which rule stops firing.
3. Use `--format json` to inspect the evidence structure and compare it with a card in the viewer.
4. Exercise: find a value that sits exactly on a boundary (A1c 6.5, glucose 126, eGFR 60) and predict the result; then check the tests that cover boundaries.

### 4.3 Developer or integrator
*Goal: reuse the glyph pipeline or add rules.*
1. Read `docs/DEVELOPER_SPEC.md` (architecture, glyph-network format, rule structure, test strategy).
2. Add a rule in `blood_panel_dx/rules.py`, add a fictional patient to `scripts/generate_fixtures.py`, regenerate fixtures and `docs/RULES.md`, and update the expected table in `tests/test_rules.py`.
3. Run `pytest -q`. The test suite checks wording guards, so a rule that uses diagnostic or treatment language will fail.
4. To rewire the pipeline, edit `blood_panel_dx/data/pipeline.gnet` (the file is validated on load).

### 4.4 Data reviewer or QA engineer
*Goal: confirm the demo is safe to share and behaves as documented.*
1. Run `pytest -q`; review `tests/test_app.py` for the notice, no-network, no-secrets and synthetic-data guards.
2. Check `SECURITY.md` for the attack surface and mitigations.
3. Verify with `--format markdown` that the notice appears at the top and bottom of generated reports.
4. Confirm every cited source in `docs/REFERENCES.md` resolves and that reference ranges are labelled illustrative.

### 4.5 Clinician or subject-matter reviewer (as a reviewer of the teaching content only)
*Goal: comment on whether the teaching rules are reasonable for a classroom.*
1. Read `docs/RULES.md`, which shows each rule's criteria, limitations and sources.
2. Open an issue on the repository with suggested corrections. This project does not accept real patient data and cannot be used clinically.

### 4.6 Administrator
*Goal: decide whether the optional advisory layer may run, and keep it off unless a local model is ready.*
1. Leave the default build as it is. The `ai` cargo feature is off, `BLOOD_PANEL_DX_AI` is unset, and nothing AI-related starts or listens.
2. If you choose to enable it, build with `--features ai`, set `BLOOD_PANEL_DX_AI=on`, point `BLOOD_PANEL_DX_AI_BASE_URL` at a local OpenAI-compatible server, and set `BLOOD_PANEL_DX_AI_HTTP_TOKEN`. The chat page and MCP endpoint bind to loopback only.
3. Review every draft yourself. The advisor cannot write files, change rules, or run the pipeline.
4. To turn it off again, unset `BLOOD_PANEL_DX_AI` or set it to `off`, or rebuild without `--features ai`.

## 4A. Workflows

### Run a classroom demonstration
1. Start the Python viewer or the Rust viewer.
2. Walk through `SYNTH-IDA`, `SYNTH-ACD`, `SYNTH-HYPO` and `SYNTH-NORMAL` as in section 4.1.
3. Export `report.md` for the selected fictional patient and read the notice at the top and bottom.

### Check a synthetic CSV before a run
1. Prepare a CSV with the header in section 6. Never use real patient data.
2. Optionally, with AI enabled, run `blood_panel_dx ai hints path/to/synthetic.csv`. The result is hints only: missing analytes and values outside the illustrative range. Hints do not start or block a run.
3. Run `--csv` with `--no-server` and read the report.

### Review a fired rule with the advisor
1. Enable AI only after a person has approved that choice (section 4.6).
2. `blood_panel_dx ai trace SYNTH-IDA` returns a draft that quotes the rule text and the criteria that held.
3. `blood_panel_dx ai summary SYNTH-IDA` returns a plain-language draft for educators that keeps the "NOT MEDICAL ADVICE" and "NOT A DIAGNOSTIC DEVICE" wording.
4. A person decides whether to keep, edit or discard the draft.

### Turn the advisor off
Any one of these is enough: build without `--features ai`; leave `BLOOD_PANEL_DX_AI` unset or set it to `off`; or use a config file with `"enabled": false`. With AI off, the viewer and reports behave as they do without the advisor.

## 5. The rules at a glance

| Rule | Family | Pattern consistent with |
|---|---|---|
| `R-ANEM-IDA` | Anemia | iron-deficiency anemia |
| `R-ANEM-MACRO` | Anemia | macrocytic anemia (large red cells) |
| `R-ANEM-ACD` | Anemia | anemia of chronic disease or inflammation |
| `R-ANEM-NORMO` | Anemia | normocytic anemia (nonspecific) |
| `R-THY-HYPO` | Thyroid | underactive thyroid (hypothyroid pattern: high TSH with low free T4) |
| `R-THY-SUBHYPO` | Thyroid | mildly underactive thyroid (subclinical hypothyroid pattern: high TSH, free T4 within range) |
| `R-THY-HYPER` | Thyroid | overactive thyroid (hyperthyroid pattern: low TSH with high free T4) |
| `R-THY-SUBHYPER` | Thyroid | mildly overactive thyroid (subclinical hyperthyroid pattern: low TSH, free T4 within range) |
| `R-GLU-DM` | Glucose | diabetes (A1c or fasting glucose in the diabetes range) |
| `R-GLU-PRE` | Glucose | prediabetes (A1c or fasting glucose in the prediabetes range) |
| `R-KID-LOWGFR` | Kidney | reduced kidney filtration (low estimated GFR) |
| `R-LIV-HEPATO` | Liver | a hepatocellular liver-enzyme pattern (ALT/AST elevated, ALP not elevated) |
| `R-LIV-CHOLEST` | Liver | a cholestatic liver-enzyme pattern (ALP and GGT elevated) |
| `R-LIV-MIXED` | Liver | a mixed liver-enzyme pattern (ALT/AST and ALP elevated) |
| `R-INF-NEUTRO` | Infection / inflammation | a neutrophil-predominant white-cell pattern (seen with bacterial infection and other acute inflammation) |
| `R-INF-LYMPHO` | Infection / inflammation | a lymphocyte-predominant white-cell pattern (seen with some viral infections among other causes) |
| `R-INF-INFLAM` | Infection / inflammation | nonspecific inflammation (raised CRP and/or ESR) |

Rules hidden when a more specific one fires: normocytic anemia (hidden by the chronic-disease rule), prediabetes range
(hidden by the diabetes range), nonspecific inflammation (hidden by the neutrophil-predominant pattern).

## 6. Using your own synthetic data

CSV with this exact header: `patient_id,age,sex,visit_date,analyte,value`.

* `patient_id`: letters, digits, `_`, `-`, up to 32 characters.
* `age`: whole number 18 to 110 (adult ranges only). `sex`: `F` or `M` (used only to pick the illustrative range).
* `visit_date`: `YYYY-MM-DD`. `analyte`: a measured code such as `HGB`, `MCV`, `FERRITIN`, `TSH`, `FT4`, `A1C`, `GLU`, `CREAT`, `ALT`, `CRP`
  (see `blood_panel_dx/analytes.py`; derived values such as `TSAT` and `EGFR` are computed for you and cannot be supplied).
* `value`: a number in the analyte's unit shown in the viewer.

**Do not use real patient information.** The program warns you, but it cannot tell the difference.

## 7. Limits and troubleshooting

* "unknown analyte" or "value out of bounds": check the code and unit against `analytes.py`.
* "age must be 18-110": the demo uses adult ranges only.
* Viewer port in use: pass `--port`.
* No pattern shown: the rule table did not match. That does not mean the values are healthy or unhealthy.
* Reference ranges are illustrative and rules are simplified; real interpretation needs context that this program does not have.

**NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.** This software is not FDA-cleared or FDA-approved and is not a medical device.
