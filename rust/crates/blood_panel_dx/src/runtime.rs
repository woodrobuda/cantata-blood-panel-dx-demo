// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
//! Load the saved glyph network and run it once per visit.

use crate::glyphnet::Network;
use crate::glyphs::{glyphs, Ingest, Report};
use crate::panels::Visit;

pub const NETWORK_TEXT: &str = include_str!("../../../../blood_panel_dx/data/pipeline.gnet");

pub struct Pipeline {
    pub net: Network,
    source_id: String,
    report_id: String,
    pub visits: usize,
}

impl Pipeline {
    pub fn new() -> Result<Self, String> {
        Self::from_network(NETWORK_TEXT)
    }

    pub fn from_network(text: &str) -> Result<Self, String> {
        let net = Network::new(text, &glyphs())?;
        let src = net.of_kind("ingest");
        let sink = net.of_kind("report");
        if src.len() != 1 || sink.len() != 1 {
            return Err("network needs exactly one ingest and one report glyph".into());
        }
        Ok(Self {
            source_id: src[0].to_string(),
            report_id: sink[0].to_string(),
            net,
            visits: 0,
        })
    }

    pub fn push(&mut self, visit: &Visit) -> Result<(), String> {
        set_ingest_current(&mut self.net, &self.source_id, visit.to_value())?;
        self.net.run()?;
        self.visits += 1;
        Ok(())
    }

    pub fn run(&mut self, visits: &[Visit]) -> Result<usize, String> {
        for v in visits {
            self.push(v)?;
        }
        Ok(self.visits)
    }

    pub fn snapshot(&self) -> serde_json::Value {
        report_snapshot(&self.net, &self.report_id)
    }
}

fn set_ingest_current(net: &mut Network, id: &str, visit: serde_json::Value) -> Result<(), String> {
    let g = net.nodes.get_mut(id).ok_or("missing ingest")?;
    // Glyph trait does not expose Ingest. Use a side channel stored in the node via Any.
    if let Some(ing) = downcast_ingest(g.as_mut()) {
        ing.current = Some(visit);
        return Ok(());
    }
    Err("ingest glyph is not Ingest".into())
}

fn report_snapshot(net: &Network, id: &str) -> serde_json::Value {
    if let Some(g) = net.nodes.get(id) {
        if let Some(rep) = downcast_report(g.as_ref()) {
            return rep.snapshot();
        }
    }
    serde_json::json!({})
}

// The Glyph trait objects need downcast. Add as_any to the trait.
fn downcast_ingest(g: &mut dyn crate::glyphnet::Glyph) -> Option<&mut Ingest> {
    g.as_ingest()
}

fn downcast_report(g: &dyn crate::glyphnet::Glyph) -> Option<&Report> {
    g.as_report()
}

impl Default for Pipeline {
    fn default() -> Self {
        Self::new().expect("shipped network")
    }
}
