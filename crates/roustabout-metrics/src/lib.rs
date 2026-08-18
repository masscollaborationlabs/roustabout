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

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct WindowMetrics {
    pub total_packets: usize,
    pub total_bytes: usize,
    pub unique_sources: usize,
    pub protocols: std::collections::BTreeMap<String, usize>,
}

pub fn summarize(records: &[PacketRecord]) -> WindowMetrics {
    let mut metrics = WindowMetrics::default();
    let mut sources = std::collections::BTreeSet::new();

    for record in records {
        metrics.total_packets += 1;
        metrics.total_bytes += record.packet_len;
        sources.insert(record.src_ip.clone());
        *metrics
            .protocols
            .entry(record.protocol.clone())
            .or_insert(0) += 1;
    }

    metrics.unique_sources = sources.len();
    metrics
}

#[cfg(test)]
mod tests {
    use super::summarize;
    use roustabout_core::PacketRecord;

    #[test]
    fn summarize_counts_packets_and_bytes() {
        let records = vec![
            PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 1, 2, 120, 1000),
            PacketRecord::new("10.0.0.1", "10.0.0.3", "icmp", 1, 0, 80, 1001),
            PacketRecord::new("10.0.0.4", "10.0.0.2", "tcp", 3, 2, 150, 1002),
        ];

        let metrics = summarize(&records);
        assert_eq!(metrics.total_packets, 3);
        assert_eq!(metrics.total_bytes, 350);
        assert_eq!(metrics.unique_sources, 2);
        assert_eq!(metrics.protocols.get("tcp"), Some(&2));
        assert_eq!(metrics.protocols.get("icmp"), Some(&1));
    }
}
