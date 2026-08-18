/*
MIT License

Copyright (c) 2026 Mass Collaboration Labs

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
*/

use roustabout_core::PacketRecord;
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct FlowSummary {
    pub packet_count: usize,
    pub bytes: usize,
    pub last_seen_ms: u64,
}

#[derive(Debug, Default)]
pub struct FlowTracker {
    flows: HashMap<String, FlowSummary>,
}

impl FlowTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, record: &PacketRecord) {
        let key = format!(
            "{}:{}->{}:{}:{}",
            record.src_ip, record.src_port, record.dst_ip, record.dst_port, record.protocol
        );
        let summary = self.flows.entry(key).or_default();
        summary.packet_count += 1;
        summary.bytes += record.packet_len;
        summary.last_seen_ms = record.timestamp_ms;
    }

    pub fn flow_count(&self) -> usize {
        self.flows.len()
    }

    pub fn get(&self, key: &str) -> Option<&FlowSummary> {
        self.flows.get(key)
    }
}

#[cfg(test)]
mod tests {
    use super::FlowTracker;
    use roustabout_core::PacketRecord;

    #[test]
    fn tracker_counts_packets_for_a_flow() {
        let mut tracker = FlowTracker::new();
        let packet = PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5000, 22, 80, 10);
        tracker.record(&packet);
        assert_eq!(tracker.flow_count(), 1);
        let key = "10.0.0.1:5000->10.0.0.2:22:tcp";
        assert_eq!(tracker.get(key).unwrap().packet_count, 1);
        assert_eq!(tracker.get(key).unwrap().bytes, 80);
    }
}
