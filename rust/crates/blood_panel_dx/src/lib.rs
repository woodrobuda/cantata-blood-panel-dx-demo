// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//
//! Educational rule-based blood-panel pattern reasoning on a small glyph pipeline.
//!
//! NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. Synthetic data only.
//! Translation of the Python package `blood_panel_dx`.

#![forbid(unsafe_code)]

pub mod analytes;
pub mod fmtutil;
pub mod glyphnet;
pub mod glyphs;
pub mod panels;
pub mod report;
pub mod rules;
pub mod runtime;
pub mod server;

pub const VERSION: &str = "0.1.0";

pub const NOTICE: &str = "NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician.";
pub const NOTICE_FULL: &str = "NOT MEDICAL ADVICE. NOT A DIAGNOSTIC DEVICE. For educational and illustrative use only, with synthetic data. Do not use for any clinical decision. Consult a licensed clinician. This software is not FDA-cleared or FDA-approved and is not a medical device.";
pub const NON_AFFILIATION: &str = "Not affiliated with or endorsed by Khoros, Khoral Research, or any laboratory, medical-device or healthcare vendor.";

pub use analytes::{analyte, analytes, Analyte, MEASURED, SEXES};
pub use panels::{load_panels, Visit};
pub use runtime::Pipeline;
