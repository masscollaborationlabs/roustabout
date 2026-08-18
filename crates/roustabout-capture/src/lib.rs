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
    use super::{parse_ipv4_packet, CaptureConfig};

    #[test]
    fn config_defaults_are_valid() {
        let cfg = CaptureConfig::default();
        assert_eq!(cfg.interface, "eth0");
        assert!(cfg.promiscuous);
    }

    #[test]
    fn parse_ipv4_tcp_packet_creates_record() {
        let mut frame = vec![0u8; 14 + 20 + 20];
        frame[12..14].copy_from_slice(&[0x08, 0x00]);
        frame[14] = 0x45;
        frame[15] = 0x00;
        frame[16..18].copy_from_slice(&(40u16).to_be_bytes());
        frame[18..20].copy_from_slice(&0x0000_u16.to_be_bytes());
        frame[20..22].copy_from_slice(&0x0000_u16.to_be_bytes());
        frame[22] = 0x40;
        frame[23] = 0x06;
        frame[24..26].copy_from_slice(&0x0000_u16.to_be_bytes());
        frame[26..30].copy_from_slice(&[10, 0, 0, 1]);
        frame[30..34].copy_from_slice(&[10, 0, 0, 2]);
        frame[34..36].copy_from_slice(&0x1234_u16.to_be_bytes());
        frame[36..38].copy_from_slice(&0x0016_u16.to_be_bytes());

        let record = parse_ipv4_packet(&frame).unwrap();
        assert_eq!(record.src_ip, "10.0.0.1");
        assert_eq!(record.dst_ip, "10.0.0.2");
        assert_eq!(record.protocol, "tcp");
        assert_eq!(record.src_port, 4660);
        assert_eq!(record.dst_port, 22);
    }
}

#[derive(Debug, Clone)]
pub struct CaptureConfig {
    pub interface: String,
    pub promiscuous: bool,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            interface: "eth0".to_string(),
            promiscuous: true,
        }
    }
}

pub fn parse_ipv4_packet(frame: &[u8]) -> Option<roustabout_core::PacketRecord> {
    let ether_type = u16::from_be_bytes([*frame.get(12)?, *frame.get(13)?]);
    if ether_type != 0x0800 {
        return None;
    }

    let ip = frame.get(14..)?;
    if ip.len() < 20 || (ip[0] >> 4) != 4 {
        return None;
    }

    let ihl = ((ip[0] & 0x0F) as usize) * 4;
    if ip.len() < ihl {
        return None;
    }

    let protocol = ip[9];
    let src_ip = ipv4_to_string(&ip[12..16]);
    let dst_ip = ipv4_to_string(&ip[16..20]);
    let payload = &ip[ihl..];

    let (src_port, dst_port) = match protocol {
        6 => {
            if payload.len() < 4 {
                return None;
            }
            (
                u16::from_be_bytes([payload[0], payload[1]]),
                u16::from_be_bytes([payload[2], payload[3]]),
            )
        }
        17 => {
            if payload.len() < 4 {
                return None;
            }
            (
                u16::from_be_bytes([payload[0], payload[1]]),
                u16::from_be_bytes([payload[2], payload[3]]),
            )
        }
        1 => (0, 0),
        _ => return None,
    };

    let proto_name = match protocol {
        1 => "icmp",
        6 => "tcp",
        17 => "udp",
        _ => return None,
    };

    Some(roustabout_core::PacketRecord::new(
        &src_ip,
        &dst_ip,
        proto_name,
        src_port,
        dst_port,
        frame.len(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64,
    ))
}

fn ipv4_to_string(bytes: &[u8]) -> String {
    format!("{}.{}.{}.{}", bytes[0], bytes[1], bytes[2], bytes[3])
}
