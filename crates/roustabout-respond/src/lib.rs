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

use roustabout_detect::Alert;

#[derive(Debug, Clone, Default)]
pub struct ResponseAction {
    pub enabled: bool,
    pub target: String,
}

pub fn respond(alert: &Alert) -> ResponseAction {
    ResponseAction {
        enabled: true,
        target: format!("notify:{}", alert.source_ip),
    }
}

#[cfg(test)]
mod tests {
    use super::respond;
    use roustabout_detect::Alert;

    #[test]
    fn response_action_emits_target_for_alert() {
        let alert = Alert {
            rule_id: "port_scan".to_string(),
            source_ip: "10.0.0.9".to_string(),
            severity: "high".to_string(),
            evidence: vec!["unique_ports=12".to_string()],
        };

        let action = respond(&alert);
        assert!(action.enabled);
        assert_eq!(action.target, "notify:10.0.0.9");
    }
}
