# roustabout — Architecture

## Overview

`roustabout` is a Rust-based network telemetry and abuse-detection system for
server-side traffic inspection. It listens to network traffic at or near the
host boundary, extracts flow-level metadata, classifies suspicious behavior, and
emits actionable alerts or mitigation actions.

The design aims to favor:

- low-level visibility into inbound and outbound traffic
- protocol-aware but non-invasive inspection
- deterministic rule-based detection first
- safe extension points for metrics exporters and response automation
- deployment on Linux hosts with minimal privileges

This project does not attempt to decrypt encrypted payloads. Instead, it inspects
cleartext handshake metadata, packet timing, sizes, flags, and state transitions
when those are observable, which keeps the system ethically and legally scoped to
traffic on networks the operator owns or is authorized to monitor.

## Goals

1. Capture traffic from a NIC or Linux packet path with low overhead.
2. Parse enough protocol metadata to identify sessions and abusive patterns.
3. Maintain per-flow state for connection timelines and traffic bursts.
4. Aggregate metrics into windows suitable for dashboards and alerts.
5. Detect port scans, floods, brute-force patterns, and abnormal behavior.
6. Emit structured alerts and optionally enforce rate limits or firewall blocks.
7. Keep the system modular so modules can be tested and replaced independently.

## Non-goals

- Full packet payload inspection or decryption of secure protocols
- End-user identity correlation beyond network metadata
- Deep application-layer protocol decoding beyond inspection required for flow
  classification
- Full-blown ML inference embedded in the core runtime

## High-level system context

```mermaid
flowchart LR
    NIC[Network Interface] --> CAP[Capture Layer]
    CAP --> DISSECT[Dissectors]
    DISSECT --> FLOW[Flow Tracker]
    FLOW --> AGG[Metrics Aggregator]
    FLOW --> DETECT[Detection Engine]
    AGG --> DASH[Dashboards / Prometheus]
    DETECT --> ALERT[Alerts / Webhooks / Logs]
    DETECT --> RESP[Mitigation Layer]
    RESP --> FW[nftables / iptables / rate-limits]
```

## Core architecture

### 1. Capture layer

The capture layer owns the job of acquiring packets from the host network stack
without introducing excessive coupling between the packet source and later
processing.

Recommended implementation approach:

- Linux primary target
- use `pcap` as the portable baseline
- use `AF_PACKET` or `AF_XDP`/eBPF for high-throughput deployments
- use `tokio::sync::mpsc` or a bounded channel to decouple I/O from parsing

Responsibilities:

- open and configure the interface or socket
- drop unsupported frames early when necessary
- normalize packet metadata into a common internal representation
- forward packets into the parser stage with bounded memory and backpressure

Important constraints:

- privileges are required for raw capture and firewall integrations
- packet loss should be explicit and measurable
- the capture layer should not perform business logic or rule evaluation

### 2. Protocol dissectors

The dissector layer converts raw packet bytes into a normalized event stream.
Each protocol handler should expose only the required metadata needed for flow
tracking and detection.

Supported protocol categories:

- Ethernet / IPv4 / IPv6
- TCP / UDP / ICMP
- SSH handshake metadata
- RDP connection metadata and TLS client hello inspection
- VNC version and security negotiation metadata
- generic port and packet-statistics profiling

Protocol behaviors to observe:

- packet sizes and inter-arrival times
- flags: SYN, ACK, RST, FIN
- handshake completion and retries
- cleartext banner strings before encryption begins
- TTL, ICMP types, and connection anomalies

The output from dissectors should be deliberately narrow: no payload reassembly,
no decrypting encrypted protocols, and no storage of arbitrary user content.

### 3. Flow tracker

The flow tracker maintains a live map of connection and protocol sessions, keyed
by a 5-tuple or equivalent normalized identity. It is the system's main state
engine.

Recommended identity:

- source IP
- source port
- destination IP
- destination port
- protocol

Tracked fields:

- packet count
- byte count
- start and end timestamps
- SYN/ACK/RST/FIN state transitions
- first and last packet times
- protocol family and tunnel hints
- per-source counters and burst windows

Implementation notes:

- use `dashmap` or a sharded concurrent map for lock-friendly access
- maintain TTL-based expiry for idle flows
- keep flow state compact to avoid unbounded memory growth
- surface flow snapshots to aggregators and detectors periodically

### 4. Metrics and aggregation layer

The aggregation layer converts raw flow activity into summaries and windows.
This layer should form the historic basis for dashboards, alerting, and model
feature extraction.

Recommended metrics:

- packets per second
- bytes per second
- flow count per window
- distinct destination count per source
- port fan-out / scan spread
- ICMP echo rate
- connection churn rate
- handshake latency and retry counts

Implementation details:

- maintain rolling time windows such as 1s, 10s, 1m
- include histograms for distribution-aware metrics
- expose Prometheus counters and gauges
- optionally emit structured JSON or Protobuf events for downstream systems

### 5. Detection engine

The detection engine evaluates normalized metrics and flow behavior according to
rule sets. It should remain deterministic and testable, with clear severity and
evidence metadata.

Core rules:

- port scan detection based on many unique destination ports from a single IP
- ICMP flood detection based on echo rate and packet size anomalies
- connection flood detection based on SYN burst patterns or half-open state
- brute-force pattern detection from repeated handshake failures or retries
- protocol anomaly detection using banner or negotiation fingerprints

Rule design principles:

- each alert must include source, target, time window, and evidence
- thresholds should be configurable via TOML or CLI flags
- detections should be idempotent within a cooldown period
- each rule should return structured severity and confidence hints

Example alert schema:

```rust
struct Alert {
    rule_id: String,
    severity: Severity,
    source_ip: String,
    target_ip: Option<String>,
    protocol: Option<String>,
    observed_at: i64,
    evidence: Vec<String>,
    window_seconds: u64,
}
```

### 6. Response and enforcement layer

This layer handles what the system does after a detection event. It should be a
separate stage so that detection remains independent from enforcement.

Possible response types:

- structured logging and syslog output
- webhook notifications
- queueing to NATS, Kafka, or gRPC clients
- temporary rate limiting with firewall rules
- blocklist insertion for a bounded TTL

Important safety rules:

- firewall actions are reversible and TTL-scoped
- rate limits should be targeted and not blanket-block shared infrastructure
- false positives should be minimized through cooldown and threshold tuning
- users should be able to disable automatic actions in production

### 7. Configuration and runtime lifecycle

The runtime should be assembled from a single config model and a small CLI
entrypoint.

```toml
[network]
interface = "eth0"
mode = "af_xdp"

[detector]
icmp_flood_per_second = 250
scan_unique_ports = 20
ssh_failed_auths_per_minute = 12

[response]
enable_firewall = true
block_ttl_seconds = 300

[logging]
level = "info"
```

Runtime lifecycle:

1. read config
2. initialize logger and metrics exporters
3. start capture loop
4. spawn parser, flow, metrics, and detection tasks
5. register outputs and mitigations
6. handle shutdown gracefully with drain and flush behavior

## Recommended crate layout

```text
roustabout/
├── Cargo.toml
├── README.md
├── docs/
│   └── ARCHITECTURE.md
├── config/
│   └── roustabout.toml
├── crates/
│   ├── roustabout-core/
│   │   ├── src/
│   │   └── Cargo.toml
│   ├── roustabout-capture/
│   │   ├── src/
│   │   └── Cargo.toml
│   ├── roustabout-proto/
│   │   ├── src/
│   │   └── Cargo.toml
│   ├── roustabout-flow/
│   │   ├── src/
│   │   └── Cargo.toml
│   ├── roustabout-metrics/
│   │   ├── src/
│   │   └── Cargo.toml
│   ├── roustabout-detect/
│   │   ├── src/
│   │   └── Cargo.toml
│   ├── roustabout-respond/
│   │   ├── src/
│   │   └── Cargo.toml
│   └── roustabout-cli/
│       ├── src/
│       └── Cargo.toml
└── tests/
    └── integration/
```

## Suggested responsibilities by crate

### `roustabout-core`

Shared types, config model, error enums, protocol identifiers, and common data
structures used across the workspace.

### `roustabout-capture`

Packet acquisition, interface configuration, packet stream abstraction, and input
normalization.

### `roustabout-proto`

Parsing logic for Ethernet/IP/TCP/UDP/ICMP and metadata-only inspection for SSH,
RDP, and VNC handshake flows.

### `roustabout-flow`

Flow table lifecycle, expiry, connection state, and metrics snapshots.

### `roustabout-metrics`

Time-window aggregation, Prometheus export, histogram calculations, and event
serialization for downstream systems.

### `roustabout-detect`

Rule engine, alert generation, anomaly detection, and confidence scoring.

### `roustabout-respond`

Webhooks, log sinks, NATS/Kafka hooks, and firewall integration logic.

### `roustabout-cli`

Binary entrypoint, CLI flags, config loading, service orchestration, and
shutdown handling.

## Data flow

The end-to-end pipeline is intentionally simple:

1. packets arrive from the network interface
2. capture normalizes them into a common frame type
3. dissectors emit metadata events for protocol and session awareness
4. flow state updates per connection and protocol
5. metrics aggregate windows and stream counts
6. detector rules evaluate thresholds and metadata anomalies
7. alerts are emitted and optional mitigation actions are triggered

This pipeline should have clear boundaries and not leak packet-processing logic
across the whole system.

## Operational considerations

### Linux privileges

Raw packet capture and firewall control often require elevated privileges. A
production deployment should run as a dedicated service account with only the
capabilities required for the task.

Recommended practice:

- systemd unit with `AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN`
- avoid full-root execution when possible
- keep packet writing, mitigation actions, and telemetry separate

### Privacy and compliance

Even when packet payloads are not inspected, metadata can still be sensitive.
The system should therefore:

- log only necessary metadata
- enforce retention windows
- avoid storing payloads in plaintext
- respect legal and organizational privacy requirements

### Reliability and performance

- use bounded channels to prevent memory blow-up
- treat packet drops as telemetry events, not silent failures
- prefer single-writer or sharded state to avoid contention
- benchmark capture throughput with representative traffic before production
  deployment

## Implementation priorities

The first milestone should be narrow and reliable:

1. packet capture from a single interface
2. IPv4/IPv6 + TCP/UDP/ICMP parsing
3. basic flow tracking
4. per-second metrics output
5. noisiest abuse rule: port scan / ICMP flood detection
6. alert emission with structured logs
7. optional firewall mitigation after the above is stable

That gives a working baseline without needing to solve all advanced protocol
analysis at once.

## Future extensions

- eBPF/XDP path for highest-performance capture
- ASN and geographic enrichment for malicious-source correlation
- model-based anomaly scoring as an optional sidecar
- persistent storage for historical detection and forensics
- dashboard UI and operational console
- dynamic policy engine for per-service allowlists or blocklist actions

## Summary

The architecture is centered on a clear packet-to-alert pipeline: capture,
normalize, classify, aggregate, evaluate, and act. The design intentionally keeps
protocol inspection metadata-only and rule-based, which makes the implementation
safer, more auditable, and easier to test than a fully payload-aware or
AI-heavy approach.
