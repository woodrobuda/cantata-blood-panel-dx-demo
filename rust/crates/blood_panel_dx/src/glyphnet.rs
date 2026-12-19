// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! A tiny glyph-network engine (written fresh for this repo; no third-party runtime).
//!
//! A *glyph* is a small unit with named input and output ports and a `step(inputs) -> outputs`
//! method.  A *network* is a saved text file of glyphs and connections, run once per record.

use std::collections::{HashMap, VecDeque};

use regex::Regex;
use serde_json::Value;

pub const MAX_GLYPHS: usize = 64;
pub const MAX_LINES: usize = 512;

#[derive(Clone, Debug)]
pub enum Param {
    Int(i64),
    Float(f64),
    Str(String),
}

impl Param {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Param::Int(v) => Some(*v as f64),
            Param::Float(v) => Some(*v),
            Param::Str(_) => None,
        }
    }
}

pub trait Glyph {
    fn kind(&self) -> &str;
    fn set_kind(&mut self, kind: &str);
    fn inputs(&self) -> &'static [&'static str];
    fn outputs(&self) -> &'static [&'static str];
    fn step(&mut self, inputs: &HashMap<String, Value>) -> Result<HashMap<String, Value>, String>;
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        None
    }
    fn as_ingest(&mut self) -> Option<&mut crate::glyphs::Ingest> {
        None
    }
    fn as_report(&self) -> Option<&crate::glyphs::Report> {
        None
    }
}

pub type Registry = HashMap<String, fn(&HashMap<String, Param>) -> Result<Box<dyn Glyph>, String>>;

fn parse_value(tok: &str) -> Param {
    if let Ok(v) = tok.parse::<i64>() {
        return Param::Int(v);
    }
    if let Ok(v) = tok.parse::<f64>() {
        return Param::Float(v);
    }
    Param::Str(tok.to_string())
}

fn id_ok(id: &str) -> bool {
    let re = Regex::new(r"^[A-Za-z0-9_]{1,16}$").expect("id regex");
    re.is_match(id)
}

pub struct ParsedNetwork {
    pub nodes: indexmap::IndexMap<String, Box<dyn Glyph>>,
    pub edges: Vec<(String, String, String, String)>,
}

pub fn parse_network(text: &str, registry: &Registry) -> Result<ParsedNetwork, String> {
    let lines: Vec<&str> = text.split('\n').collect();
    // Python splitlines() drops a trailing empty line from a final newline, but counts
    // every line including blanks. Match splitlines: if the text ends with a newline,
    // the last empty piece is not a line.
    let line_count = if text.is_empty() {
        0
    } else if text.ends_with('\n') {
        lines.len() - 1
    } else {
        lines.len()
    };
    if line_count > MAX_LINES {
        return Err("network file too long".into());
    }
    let mut nodes: indexmap::IndexMap<String, Box<dyn Glyph>> = indexmap::IndexMap::new();
    let mut edges: Vec<(String, String, String, String)> = Vec::new();
    let connect_re = Regex::new(r"^connect (\w+)\.(\w+) -> (\w+)\.(\w+)$").expect("connect regex");
    let iter_lines: Vec<&str> = if text.is_empty() {
        Vec::new()
    } else if text.ends_with('\n') {
        lines[..lines.len() - 1].to_vec()
    } else {
        lines
    };
    for (idx, raw) in iter_lines.iter().enumerate() {
        let n = idx + 1;
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let tok: Vec<&str> = line.split_whitespace().collect();
        if tok[0] == "glyph" {
            if tok.len() < 3 || !id_ok(tok[1]) || nodes.contains_key(tok[1]) {
                return Err(format!("line {n}: bad or duplicate glyph id"));
            }
            if !registry.contains_key(tok[2]) {
                let shown: String = tok[2].chars().take(20).collect();
                return Err(format!("line {n}: unknown glyph kind {shown:?}"));
            }
            let rest = &tok[3..];
            if !rest.len().is_multiple_of(2) || rest.iter().step_by(2).any(|r| !r.starts_with('-'))
            {
                return Err(format!("line {n}: parameters must be '-name value' pairs"));
            }
            let mut params = HashMap::new();
            for pair in rest.chunks(2) {
                params.insert(pair[0][1..].to_string(), parse_value(pair[1]));
            }
            if nodes.len() >= MAX_GLYPHS {
                return Err("too many glyphs".into());
            }
            let mut g = registry[tok[2]](&params)?;
            g.set_kind(tok[2]);
            nodes.insert(tok[1].to_string(), g);
        } else if tok[0] == "connect" {
            let joined = tok.join(" ");
            let Some(m) = connect_re.captures(&joined) else {
                return Err(format!("line {n}: expected 'connect A.port -> B.port'"));
            };
            edges.push((
                m[1].to_string(),
                m[2].to_string(),
                m[3].to_string(),
                m[4].to_string(),
            ));
        } else {
            let shown: String = tok[0].chars().take(20).collect();
            return Err(format!("line {n}: unknown statement {shown:?}"));
        }
    }
    let mut fed: HashMap<(String, String), usize> = HashMap::new();
    for (s, op, d, ip) in &edges {
        if !nodes.contains_key(s) || !nodes.contains_key(d) {
            return Err(format!("connection refers to unknown glyph: {s}->{d}"));
        }
        if !nodes[s].outputs().contains(&op.as_str()) || !nodes[d].inputs().contains(&ip.as_str()) {
            return Err(format!("unknown port in connection {s}.{op} -> {d}.{ip}"));
        }
        *fed.entry((d.clone(), ip.clone())).or_insert(0) += 1;
    }
    for (nid, g) in &nodes {
        for ip in g.inputs() {
            if fed
                .get(&(nid.clone(), (*ip).to_string()))
                .copied()
                .unwrap_or(0)
                != 1
            {
                return Err(format!("input {nid}.{ip} must be connected exactly once"));
            }
        }
    }
    Ok(ParsedNetwork { nodes, edges })
}

pub struct Network {
    pub nodes: indexmap::IndexMap<String, Box<dyn Glyph>>,
    pub edges: Vec<(String, String, String, String)>,
    pub order: Vec<String>,
}

impl Network {
    pub fn new(text: &str, registry: &Registry) -> Result<Self, String> {
        let parsed = parse_network(text, registry)?;
        let order = toposort(&parsed.nodes, &parsed.edges)?;
        Ok(Self {
            nodes: parsed.nodes,
            edges: parsed.edges,
            order,
        })
    }

    pub fn of_kind(&self, kind: &str) -> Vec<&str> {
        self.nodes
            .iter()
            .filter(|(_, g)| g.kind() == kind)
            .map(|(id, _)| id.as_str())
            .collect()
    }

    pub fn run(&mut self) -> Result<(), String> {
        let mut results: HashMap<String, HashMap<String, Value>> = HashMap::new();
        for nid in &self.order {
            let mut ins = HashMap::new();
            for (s, op, d, ip) in &self.edges {
                if d == nid {
                    let val = results
                        .get(s)
                        .and_then(|m| m.get(op))
                        .cloned()
                        .ok_or_else(|| format!("missing output {s}.{op}"))?;
                    ins.insert(ip.clone(), val);
                }
            }
            let out = self
                .nodes
                .get_mut(nid)
                .ok_or_else(|| format!("missing glyph {nid}"))?
                .step(&ins)?;
            results.insert(nid.clone(), out);
        }
        Ok(())
    }
}

fn toposort(
    nodes: &indexmap::IndexMap<String, Box<dyn Glyph>>,
    edges: &[(String, String, String, String)],
) -> Result<Vec<String>, String> {
    let mut indeg: HashMap<String, usize> = nodes.keys().map(|n| (n.clone(), 0)).collect();
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for (s, _, d, _) in edges {
        *indeg.get_mut(d).unwrap() += 1;
        out.entry(s.clone()).or_default().push(d.clone());
    }
    let mut ready: Vec<String> = indeg
        .iter()
        .filter(|(_, k)| **k == 0)
        .map(|(n, _)| n.clone())
        .collect();
    ready.sort();
    let mut q: VecDeque<String> = ready.into();
    let mut order = Vec::new();
    while let Some(n) = q.pop_front() {
        order.push(n.clone());
        if let Some(dests) = out.get(&n) {
            for d in dests {
                let e = indeg.get_mut(d).unwrap();
                *e -= 1;
                if *e == 0 {
                    q.push_back(d.clone());
                }
            }
        }
    }
    if order.len() != nodes.len() {
        return Err("network has a cycle".into());
    }
    Ok(order)
}
