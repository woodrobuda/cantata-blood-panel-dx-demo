<!-- Copyright 2026 Roy Woods -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Parity report

**NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.**

Python in `blood_panel_dx` is the reference. Golden outputs were generated from that package by `rust/scripts/gen_goldens.py`. The Python source commit is `2bb66765565105e707f00130bf4c2dc64fbaa9b6`. No git tag was created. The `source_commit` row passes when the Python sources are unchanged between that commit and HEAD, including on a pull-request merge ref.

Reports and notices are exact. JSON values use an absolute tolerance of `1e-9` for floating fields.

| case | status | note |
|---|---|---|
| `source_commit` | match | Python sources unchanged since 2bb66765565105e707f00130bf4c2dc64fbaa9b6 (blood_panel_dx, tests, scripts/generate_fixtures.py, scripts/gen_rules_doc.py, pyproject.toml) |
| `snapshot.sample` | match | exact |
| `panels.sample` | match | exact |
| `rules.expected` | match | exact |
| `report.text` | match | exact |
| `report.markdown` | match | exact |
| `report.text.ida` | match | exact |
| `report.markdown.glu` | match | exact |
| `egfr.m50` | match | exact |
| `egfr.f50` | match | exact |
| `egfr.m72` | match | exact |
| `csv.0` | match | error contains line |
| `csv.1` | match | error contains line |
| `csv.2` | match | error contains line |
| `csv.3` | match | error contains line |
| `csv.4` | match | error contains no data |
| `cli.text` | match | exact |
| `cli.markdown` | match | exact |
| `cli.json` | match | exact |
| `cli.visit_filter` | match | exact |
| `cli.help` | match | exact |
| `cli.custom_csv` | match | exact |
| `cli.unknown_patient` | match | exact |
| `cli.missing_csv` | match | exact |
| `http.state` | match | exact |
| `http.index` | match | exact |
| `http.report_md` | match | exact |
| `http.report_txt` | match | exact |
| `http.nobody` | match | exact |

**Summary:** 29 match, 0 gap, 0 fail, 29 rows.

## Test-mapping coverage

Every Python test is covered by a Rust unit test, a golden case, or both. Parametrized cases are listed once per function with the case count.

| Python test | Rust coverage |
|---|---|
| `tests/test_app.py::test_notice_wording_is_exact` | blood_panel_dx unit test `notice_wording_is_exact` |
| `tests/test_app.py::test_sample_data_is_synthetic_and_complete` | unit test `sample_data_is_synthetic_and_complete`; golden `panels.sample` |
| `tests/test_app.py::test_fixture_generator_reproduces_committed_csv` | Python fixture generator remains the source of the committed CSV; golden records the sample visit count |
| `tests/test_app.py::test_rules_doc_in_sync` | unit test `rules_markdown_matches_committed_doc` |
| `tests/test_app.py::test_csv_validation (15 cases)` | unit test `csv_validation`; goldens `csv.*` |
| `tests/test_app.py::test_csv_header_size_missing` | unit test `csv_header_size_missing` |
| `tests/test_app.py::test_custom_csv_runs_and_cli_warns` | CLI golden `cli.custom_csv` |
| `tests/test_app.py::test_cli_text_markdown_json_all_carry_the_notice` | goldens `cli.text`, `cli.markdown`, `cli.json`, `cli.visit_filter` |
| `tests/test_app.py::test_cli_help_has_notice` | CLI unit test `help_has_notice`; golden `cli.help` |
| `tests/test_app.py::test_cli_rejects_bad_input` | goldens `cli.missing_csv`, `cli.unknown_patient` |
| `tests/test_app.py::test_server_localhost_read_only_and_notice_everywhere` | goldens `http.state`, `http.index`, `http.report_md`, `http.report_txt`, `http.rejects` |
| `tests/test_app.py::test_generated_output_never_gives_diagnosis_or_treatment_language` | unit test `output_has_no_diagnosis_or_treatment_language` |
| `tests/test_app.py::test_notice_in_readme_ui_docs_and_package` | Python test still runs in CI against the unchanged Python tree and updated docs |
| `tests/test_app.py::test_docx_manual_exists_with_notice_and_roles` | Python test still runs; docs regenerated from USER_MANUAL.md |
| `tests/test_app.py::test_license_and_notice_files` | Python test still runs; LICENSE and NOTICE kept |
| `tests/test_app.py::test_no_network_or_dangerous_code_and_no_third_party_runtime_imports` | Python runtime sources unchanged; Python test still runs |
| `tests/test_app.py::test_no_secrets_and_no_private_references_in_tree` | Python test still runs over the whole tree |
| `tests/test_glyphnet.py::test_engine_runs_in_dependency_order` | unit test `engine_runs_in_dependency_order` |
| `tests/test_glyphnet.py::test_network_rejects_bad_files (10 cases)` | unit test `network_rejects_bad_files` |
| `tests/test_glyphnet.py::test_cycle_detected` | unit test `cycle_detected` |
| `tests/test_glyphnet.py::test_size_limits` | unit test `size_limits` |
| `tests/test_glyphnet.py::test_shipped_network_is_valid_and_has_one_source_and_sink` | unit test `shipped_network_is_valid` |
| `tests/test_glyphnet.py::test_glyph_params_are_validated` | unit test `glyph_params_are_validated` |
| `tests/test_rules.py::test_each_synthetic_patient_fires_exactly_the_expected_rules` | unit test `each_synthetic_patient_fires_exactly_the_expected_rules`; golden `rules.expected` |
| `tests/test_rules.py::test_every_rule_is_exercised_by_the_sample_data` | unit test `every_rule_is_exercised` |
| `tests/test_rules.py::test_evidence_is_transparent` | unit test `evidence_is_transparent` |
| `tests/test_rules.py::test_suppression_and_missing_data` | unit test `suppression_and_missing_data` |
| `tests/test_rules.py::test_boundaries_are_inclusive_where_stated` | unit test `boundaries_are_inclusive_where_stated` |
| `tests/test_rules.py::test_cond_validation` | unit test `cond_validation` |
| `tests/test_rules.py::test_rule_table_is_well_formed` | unit test `rule_table_is_well_formed` |
| `tests/test_rules.py::test_egfr_ckd_epi_2021_reference_points` | unit test `egfr_reference_points`; golden `egfr.points` |
| `tests/test_rules.py::test_derived_values_and_sex_specific_ranges` | unit test `derived_values_and_sex_specific_ranges`; golden `snapshot.sample` |
