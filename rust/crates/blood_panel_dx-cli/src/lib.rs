// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! CLI: blood_panel_dx [--csv FILE] [--patient ID] [--format text|markdown|json] [--no-server]

use blood_panel_dx::panels::load_panels;
use blood_panel_dx::report::{format_markdown, format_text};
use blood_panel_dx::runtime::Pipeline;
use blood_panel_dx::NOTICE_FULL;
use clap::{Arg, ArgAction, Command};

pub struct Outcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Outcome {
    fn out(code: i32, stdout: impl Into<String>) -> Self {
        Self {
            code,
            stdout: stdout.into(),
            stderr: String::new(),
        }
    }
    fn err(code: i32, stderr: impl Into<String>) -> Self {
        Self {
            code,
            stdout: String::new(),
            stderr: stderr.into(),
        }
    }
}

pub fn command() -> Command {
    Command::new("blood_panel_dx")
        .about(format!(
            "Rule-based blood-panel pattern reasoning on a glyph pipeline. {NOTICE_FULL}"
        ))
        .arg(
            Arg::new("csv")
                .long("csv")
                .default_value("sample")
                .help("'sample' (built-in synthetic data) or a SYNTHETIC panel CSV. Never use real patient data."),
        )
        .arg(Arg::new("patient").long("patient").help("limit the report to one patient id"))
        .arg(
            Arg::new("visit")
                .long("visit")
                .help("limit the report to one visit date (YYYY-MM-DD)"),
        )
        .arg(
            Arg::new("format")
                .long("format")
                .value_parser(["text", "markdown", "json"])
                .default_value("text"),
        )
        .arg(
            Arg::new("port")
                .long("port")
                .value_parser(clap::value_parser!(u16))
                .default_value("8767")
                .help("viewer port on 127.0.0.1"),
        )
        .arg(
            Arg::new("no-server")
                .long("no-server")
                .action(ArgAction::SetTrue)
                .help("print the report and exit"),
        )
}

pub fn invoke(args: &[String]) -> Outcome {
    if args.first().map(String::as_str) == Some("ai") {
        return ai_dispatch(&args[1..]);
    }
    let mut argv = vec!["blood_panel_dx".to_string()];
    argv.extend(args.iter().cloned());
    let matches = match command().try_get_matches_from(&argv) {
        Ok(m) => m,
        Err(e) => {
            let code = if e.kind() == clap::error::ErrorKind::DisplayHelp
                || e.kind() == clap::error::ErrorKind::DisplayVersion
            {
                0
            } else {
                2
            };
            let text = e.to_string();
            return if code == 0 {
                Outcome::out(0, text)
            } else {
                Outcome::err(2, text)
            };
        }
    };
    let csv = matches
        .get_one::<String>("csv")
        .cloned()
        .unwrap_or_else(|| "sample".into());
    let patient = matches.get_one::<String>("patient").cloned();
    let visit = matches.get_one::<String>("visit").cloned();
    let format = matches
        .get_one::<String>("format")
        .cloned()
        .unwrap_or_else(|| "text".into());
    let port = *matches.get_one::<u16>("port").unwrap_or(&8767);
    let no_server = matches.get_flag("no-server");

    let visits = match load_panels(&csv) {
        Ok(v) => v,
        Err(e) => return Outcome::err(2, format!("error: {e}\n")),
    };
    if let Some(pid) = &patient {
        if !visits.iter().any(|v| v.patient == *pid) {
            return Outcome::err(2, format!("error: unknown patient {pid:?}\n"));
        }
    }
    let mut pipe = match Pipeline::new() {
        Ok(p) => p,
        Err(e) => return Outcome::err(2, format!("error: {e}\n")),
    };
    if let Err(e) = pipe.run(&visits) {
        return Outcome::err(2, format!("error: {e}\n"));
    }
    let mut stderr = String::new();
    if csv != "sample" {
        stderr.push_str("WARNING: synthetic data only; do not load real patient information.\n");
    }
    let snap = pipe.snapshot();
    if format == "json" {
        stderr.push_str(NOTICE_FULL);
        stderr.push('\n');
        return Outcome {
            code: 0,
            stdout: format!("{}\n", python_indent1(&snap)),
            stderr,
        };
    }
    let stdout = if format == "markdown" {
        format!(
            "{}\n",
            format_markdown(&snap, patient.as_deref(), visit.as_deref())
        )
    } else {
        format!(
            "{}\n",
            format_text(&snap, patient.as_deref(), visit.as_deref())
        )
    };
    if no_server || format != "text" {
        return Outcome {
            code: 0,
            stdout,
            stderr,
        };
    }
    // Server path is handled by main(); invoke() used by tests prints and returns.
    let _ = port;
    Outcome {
        code: 0,
        stdout,
        stderr,
    }
}

fn python_indent1(v: &serde_json::Value) -> String {
    // serde_json pretty uses 2 spaces. Python CLI uses indent=1.
    let pretty = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".into());
    pretty
        .lines()
        .map(|line| {
            let spaces = line.chars().take_while(|c| *c == ' ').count();
            let rest = &line[spaces..];
            format!("{}{rest}", " ".repeat(spaces / 2))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn run_server_if_needed(args: &[String], outcome: &Outcome) -> Outcome {
    if outcome.code != 0 {
        return Outcome {
            code: outcome.code,
            stdout: outcome.stdout.clone(),
            stderr: outcome.stderr.clone(),
        };
    }
    if args.first().map(String::as_str) == Some("ai") {
        return Outcome {
            code: outcome.code,
            stdout: outcome.stdout.clone(),
            stderr: outcome.stderr.clone(),
        };
    }
    let mut argv = vec!["blood_panel_dx".to_string()];
    argv.extend(args.iter().cloned());
    let Ok(matches) = command().try_get_matches_from(&argv) else {
        return Outcome {
            code: outcome.code,
            stdout: outcome.stdout.clone(),
            stderr: outcome.stderr.clone(),
        };
    };
    let format = matches
        .get_one::<String>("format")
        .cloned()
        .unwrap_or_else(|| "text".into());
    let no_server = matches.get_flag("no-server");
    if no_server || format != "text" {
        return Outcome {
            code: outcome.code,
            stdout: outcome.stdout.clone(),
            stderr: outcome.stderr.clone(),
        };
    }
    let csv = matches
        .get_one::<String>("csv")
        .cloned()
        .unwrap_or_else(|| "sample".into());
    let port = *matches.get_one::<u16>("port").unwrap_or(&8767);
    let visits = load_panels(&csv).unwrap();
    let mut pipe = Pipeline::new().unwrap();
    pipe.run(&visits).unwrap();
    let snap = pipe.snapshot();
    print!("{}", outcome.stdout);
    if !outcome.stdout.ends_with('\n') {
        println!();
    }
    eprint!("{}", outcome.stderr);
    if let Err(e) = blood_panel_dx::server::serve_blocking(snap, port) {
        return Outcome::err(1, format!("{e}\n"));
    }
    Outcome::out(0, "")
}

fn ai_dispatch(args: &[String]) -> Outcome {
    #[cfg(not(feature = "ai"))]
    {
        let _ = args;
        Outcome::err(
            2,
            "AI is disabled in this build (cargo feature `ai` is off). Nothing is listening.\n",
        )
    }
    #[cfg(feature = "ai")]
    {
        ai_on(args)
    }
}

#[cfg(feature = "ai")]
fn ai_on(args: &[String]) -> Outcome {
    let cfg = match blood_panel_dx_ai::load_config() {
        Ok(c) => c,
        Err(e) => return Outcome::err(2, format!("{e}\n")),
    };
    let cmd = args.first().map(String::as_str).unwrap_or("status");
    if !cfg.enabled && cmd != "status" {
        return Outcome::err(
            2,
            "AI is disabled (BLOOD_PANEL_DX_AI is off and no config enables it). Nothing is listening.\n",
        );
    }
    fn show<E: std::fmt::Display>(result: Result<String, E>) -> Outcome {
        match result {
            Ok(body) => Outcome::out(0, format!("{body}\n")),
            Err(e) => Outcome::err(2, format!("{e}\n")),
        }
    }
    match cmd {
        "status" => Outcome::out(
            0,
            format!(
                "{{\"enabled\":{},\"listening\":false}}\n",
                if cfg.enabled { "true" } else { "false" }
            ),
        ),
        "serve" => match blood_panel_dx_ai::serve(&cfg) {
            Ok(()) => Outcome::out(0, ""),
            Err(e) => Outcome::err(2, format!("{e}\nNothing is listening.\n")),
        },
        "mcp" => match blood_panel_dx_ai::mcp_stdio(&cfg) {
            Ok(()) => Outcome::out(0, ""),
            Err(e) => Outcome::err(2, format!("{e}\nNothing is listening.\n")),
        },
        "trace" => {
            let patient = args.get(1).map(String::as_str).unwrap_or("SYNTH-IDA");
            show(blood_panel_dx_ai::trace_live(&cfg, patient, None))
        }
        "summary" => {
            let patient = args.get(1).map(String::as_str).unwrap_or("SYNTH-IDA");
            show(blood_panel_dx_ai::summary_live(&cfg, patient, None))
        }
        "hints" => {
            let csv = args.get(1).map(String::as_str).unwrap_or("sample");
            show(blood_panel_dx_ai::hints_live(&cfg, csv))
        }
        _ => Outcome::err(
            2,
            "usage: blood_panel_dx ai status|trace|summary|hints|mcp|serve\n",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_has_notice() {
        let h = invoke(&["--help".into()]);
        assert_eq!(h.code, 0);
        assert!(h.stdout.contains("NOT A DIAGNOSTIC DEVICE"), "{}", h.stdout);
    }

    #[test]
    fn ai_off_does_not_listen() {
        let o = invoke(&["ai".into(), "serve".into()]);
        assert_ne!(o.code, 0);
        let blob = format!("{}{}", o.stdout, o.stderr);
        assert!(
            blob.contains("Nothing is listening") || blob.contains("disabled"),
            "{blob}"
        );
    }
}
