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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtocolDescriptor {
    pub protocol: String,
    pub category: String,
    pub metadata: Vec<String>,
}

pub fn classify_packet(record: &PacketRecord) -> ProtocolDescriptor {
    let category = match record.protocol.as_str() {
        "icmp" => "icmp",
        "tcp" => "transport",
        "udp" => "transport",
        _ => "unknown",
    };

    ProtocolDescriptor {
        protocol: record.protocol.clone(),
        category: category.to_string(),
        metadata: vec![
            format!("src:{}:{}", record.src_ip, record.src_port),
            format!("dst:{}:{}", record.dst_ip, record.dst_port),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::classify_packet;
    use roustabout_core::PacketRecord;

    #[test]
    fn tcp_packet_is_classified_as_transport() {
        let record = PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 4000, 22, 128, 1_000);
        let desc = classify_packet(&record);
        assert_eq!(desc.category, "transport");
        assert_eq!(desc.protocol, "tcp");
    }
}
