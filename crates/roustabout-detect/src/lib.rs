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

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Alert {
    pub rule_id: String,
    pub source_ip: String,
    pub severity: String,
    pub evidence: Vec<String>,
}

pub fn detect_port_scan(source_ip: &str, unique_ports: usize) -> Option<Alert> {
    if unique_ports >= 10 {
        Some(Alert {
            rule_id: "port_scan".to_string(),
            source_ip: source_ip.to_string(),
            severity: "high".to_string(),
            evidence: vec![format!("unique_ports={unique_ports}")],
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::detect_port_scan;

    #[test]
    fn detects_high_port_scan_activity() {
        let alert = detect_port_scan("10.0.0.9", 12).unwrap();
        assert_eq!(alert.rule_id, "port_scan");
        assert_eq!(alert.severity, "high");
    }
}
