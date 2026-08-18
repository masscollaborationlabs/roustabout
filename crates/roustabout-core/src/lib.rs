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

#[cfg(test)]
mod tests {
    use super::PacketRecord;

    #[test]
    fn packet_record_should_round_trip() {
        let record = PacketRecord::new("10.0.0.2", "10.0.0.3", "tcp", 1234, 443, 64, 1000);
        let json = serde_json::to_string(&record).unwrap();
        let decoded: PacketRecord = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.src_ip, "10.0.0.2");
        assert_eq!(decoded.dst_ip, "10.0.0.3");
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PacketRecord {
    pub src_ip: String,
    pub dst_ip: String,
    pub protocol: String,
    pub src_port: u16,
    pub dst_port: u16,
    pub packet_len: usize,
    pub timestamp_ms: u64,
}

impl PacketRecord {
    pub fn new(
        src_ip: &str,
        dst_ip: &str,
        protocol: &str,
        src_port: u16,
        dst_port: u16,
        packet_len: usize,
        timestamp_ms: u64,
    ) -> Self {
        Self {
            src_ip: src_ip.to_string(),
            dst_ip: dst_ip.to_string(),
            protocol: protocol.to_string(),
            src_port,
            dst_port,
            packet_len,
            timestamp_ms,
        }
    }
}
