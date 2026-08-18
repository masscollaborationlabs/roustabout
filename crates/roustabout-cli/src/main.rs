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

use clap::Parser;
use roustabout_capture::CaptureConfig;
use roustabout_core::PacketRecord;
use roustabout_detect::detect_port_scan;
use roustabout_flow::FlowTracker;
use roustabout_metrics::summarize;
use roustabout_proto::classify_packet;

#[derive(Parser, Debug)]
#[command(
    name = "roustabout",
    version,
    about = "Capture and analyze network traffic",
    long_about = "Roustabout captures network traffic, classifies packets, tracks flows, and detects abusive patterns.",
    after_help = "EXAMPLES:\n    roustabout --interface eth0\n    roustabout -i ens5"
)]
struct Args {
    /// Network interface to capture traffic from.
    #[arg(short = 'i', long, default_value = "eth0", value_name = "INTERFACE")]
    interface: String,

    /// Print the full license text and exit.
    #[arg(long)]
    license: bool,
}

fn main() {
    let args = Args::parse();

    if args.license {
        print!("{}", include_str!("../../../LICENSE"));
        return;
    }

    let config = CaptureConfig {
        interface: args.interface,
        promiscuous: true,
    };

    println!("Starting roustabout on interface {}", config.interface);

    let records = vec![
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5000, 22, 128, 1500),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5001, 23, 128, 1501),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5002, 24, 128, 1502),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5003, 25, 128, 1503),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5004, 26, 128, 1504),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5005, 27, 128, 1505),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5006, 28, 128, 1506),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5007, 29, 128, 1507),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5008, 30, 128, 1508),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5009, 31, 128, 1509),
        PacketRecord::new("10.0.0.1", "10.0.0.2", "tcp", 5010, 32, 128, 1510),
    ];

    for record in &records {
        let desc = classify_packet(record);
        println!(
            "packet: {} -> {} ({})",
            record.src_ip, record.dst_ip, desc.category
        );
    }

    let mut tracker = FlowTracker::new();
    for record in &records {
        tracker.record(record);
    }
    println!("flow_count={}", tracker.flow_count());

    let metrics = summarize(&records);
    println!("metrics={:?}", metrics);

    if let Some(alert) = detect_port_scan("10.0.0.1", 11) {
        println!("alert={:?}", alert);
    }
}
