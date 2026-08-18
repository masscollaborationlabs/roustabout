# roustabout — Architecture

## Purpose

`roustabout` is a Rust network-analysis and anti-spam service that runs on a
server host and captures/inspects all inbound and outbound traffic, including
sessions from remote-access protocols (SSH, VNC, RDP) and simple probes
(ICMP ping). It extracts per-flow metrics, detects abusive/spam-like patterns
(port scans, brute-force login attempts, flood pings, connection abuse), and
feeds normalized metrics to downstream consumers (dashboards, alerting, or
AI-based classifiers) without decrypting protocol payloads.

> Note: for encrypted protocols (SSH, RDP with TLS/CredSSP, VNC with
> authentication), the tool only observes metadata (timing, packet sizes,
> connection state, handshake fingerprints) — it does not attempt to decrypt
> or break encryption. This keeps the tool legal/ethical to operate on
> infrastructure you own or are authorized to monitor.

## High-level components

```mermaid
flowchart LR
    NIC[Network Interface] --> CAP[Capture Engine]
    CAP --> DEC[Protocol Dissectors]
    DEC --> FLOW[Flow Tracker]
    FLOW --> METRICS[Metrics Engine]
    FLOW --> DETECT[Anti-Spam / Anomaly Detector]
    METRICS --> SINK1[Storage - time series DB]
    METRICS --> SINK2[AI bot feed - gRPC/NATS]
    DETECT --> ALERT[Alerting - webhook/syslog]
    DETECT --> FW[Firewall action - nftables/iptables hook]
```

### 1. Capture Engine (`roustabout-capture`)
- Uses `pnet` or `pcap`/`libpcap` bindings (`pcap` crate) to open the NIC in
  promiscuous mode, or `AF_PACKET`/`AF_XDP` sockets on Linux for high
  throughput (via `xdp`/`aya` eBPF for zero-copy capture at line rate).
- Optionally reads from `nflog`/`nfqueue` if only server-local traffic
  (not full promiscuous capture) is needed.
- Emits raw frames on an async channel (`tokio::sync::mpsc`) to decouple
  capture from processing and avoid dropped packets.

### 2. Protocol Dissectors (`roustabout-proto`)
- Ethernet/IP/TCP/UDP/ICMP parsing via `pnet_packet` or `etherparse`.
- Per-protocol shallow inspectors (metadata only, not full parsers):
  - **ICMP**: echo request/reply rate, TTL, payload size — detects ping
    floods and OS fingerprint anomalies.
  - **SSH**: reads the cleartext version-exchange banner
    (`SSH-2.0-...`) and KEX algorithm negotiation, tracks handshake
    duration and auth-attempt cadence via packet timing/size sequences
    (no decryption needed since these are exchanged in the clear before
    encryption starts).
  - **RDP**: X.224/TPKT connection request cookie, and TLS ClientHello
    (SNI/cipher list) via `tls-parser` for JA3-like fingerprinting.
  - **VNC**: `RFB` version handshake string and security-type negotiation
    (sent in clear before the auth challenge).
- All dissectors are metadata-only and stop before any encrypted payload.

### 3. Flow Tracker (`roustabout-flow`)
- Maintains a concurrent flow table keyed by 5-tuple
  (src ip/port, dst ip/port, proto) using `dashmap`.
- Tracks per-flow counters: packet count, byte count, inter-arrival time,
  retransmits, SYN/RST/FIN flags, duration, protocol tag.
- Expires idle flows with a TTL sweep (`tokio::time::interval`).

### 4. Metrics Engine (`roustabout-metrics`)
- Aggregates flow data into windowed metrics (per-second/per-minute) using
  `hdrhistogram` for latency/size distributions.
- Exposes Prometheus-compatible metrics (`metrics` + `metrics-exporter-prometheus`)
  and/or streams structured events (JSON/protobuf) to an AI-bot ingestion
  endpoint (gRPC via `tonic`, or NATS/Kafka).

### 5. Anti-Spam / Anomaly Detector (`roustabout-detect`)
- Rule-based detectors, e.g.:
  - Ping flood: > N ICMP echo/sec from one source.
  - SSH brute force: > N failed handshakes/min from one source/ASN.
  - Port scan: single source touching > N distinct ports/sec.
  - Connection flood / SYN flood: half-open connection rate threshold.
- Optional statistical/ML layer: rolling z-score or EWMA on per-source
  metrics, with hooks to export feature vectors for an external AI model to
  score (keeps the Rust core simple and deterministic; ML scoring can be a
  pluggable sidecar).
- Emits `SpamEvent`/`Alert` structs with severity, source, evidence.

### 6. Response / Alerting (`roustabout-respond`)
- Pluggable actions: log (structured `tracing` + `syslog`), webhook
  (`reqwest`), or active mitigation via `nftables`/`iptables` rule insertion
  (through `rtnetlink`/shelling out to `nft`) to rate-limit or ban an
  offending source IP for a cooldown period.
- All automated firewall actions are rate-limited and reversible (TTL'd
  rules) to avoid accidental self-lockout.

## Suggested crate layout (Cargo workspace)

```
roustabout/
  Cargo.toml                # workspace
  crates/
    roustabout-capture/      # NIC/AF_PACKET/pcap capture
    roustabout-proto/        # protocol dissectors (SSH/RDP/VNC/ICMP/TCP/UDP)
    roustabout-flow/         # flow table + expiry
    roustabout-metrics/      # aggregation + exporters
    roustabout-detect/       # anti-spam rules + anomaly scoring
    roustabout-respond/      # alerting + firewall actions
    roustabout-cli/          # binary: config, daemon wiring, CLI flags
  docs/
    ARCHITECTURE.md
  config/
    roustabout.toml          # interfaces, thresholds, sinks
```

## Key crates

| Concern                | Crate(s)                                   |
|-------------------------|---------------------------------------------|
| Packet capture          | `pnet`, `pcap`, or `aya` (eBPF/XDP)          |
| Packet parsing          | `pnet_packet`, `etherparse`, `tls-parser`    |
| Async runtime           | `tokio`                                      |
| Concurrent flow table   | `dashmap`                                    |
| Metrics                 | `metrics`, `metrics-exporter-prometheus`, `hdrhistogram` |
| Logging/tracing         | `tracing`, `tracing-subscriber`              |
| Config                  | `serde`, `toml`, `clap`                      |
| Alerting transport      | `reqwest`, `tonic` (gRPC), `rdkafka`/`async-nats` |
| Firewall integration    | `rtnetlink`, or shell out to `nft`           |

## Operational notes

- **Permissions**: raw packet capture requires `CAP_NET_RAW`/`CAP_NET_ADMIN`
  (or root); run as a systemd service with only those capabilities granted
  (`AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN`), not full root.
- **Privacy/compliance**: only deploy on infrastructure you own/administer or
  are explicitly authorized to monitor; log retention and payload handling
  should follow applicable data-protection policy since packet metadata can
  be sensitive.
- **Performance target**: AF_XDP/eBPF capture path for multi-Gbps line rate;
  fallback to `pcap` for simpler/lower-throughput deployments.
