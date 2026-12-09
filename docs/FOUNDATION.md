# Health data foundation

| Document control | Value |
|---|---|
| Internal document revision | rev.1 |
| External document version | 1.0.0 (development edition) |
| Last edited | 2026-12-09T22:12:23+00:00 |
| Status | Development candidate; synthetic-only |
| Canonical location | GoreeCloud/health/docs/FOUNDATION.md |


The first development increment uses a dependency-free Rust core and synthetic-only CLI. It is intentionally not a server or an authorization boundary. No real health records, external APIs, credentials, or deployment are supported.

The model retains original quantity, normalized quantity, profile identifier, provider/record key, UTC millisecond interval, source UTC offset and measurement method. It uses unsigned fixed-point thousandths and checked conversions with nearest rounding; conversion is not a clinical validation. Provider record identity is scoped by a single-profile ledger. Exact replay is idempotent; a conflicting record is rejected and the original retained. There is no update/deletion or persistence API yet.

Step aggregation uses half-open intervals. Overlapping records and boundary-crossing records are excluded, not apportioned or silently summed. Counts are diagnostic; boundary and overlap categories may intersect. Accepted coverage is duration of accepted records only, not wear time, data completeness or a daily total. No winner is chosen automatically. Source priority, user review, durable storage, authorization, consent, corrections, tombstones and timezone identifiers remain planned.

Run `cargo test --workspace --locked` and `cargo run --locked -p gc-health -- demo`. The demo accepts no input and uses fabricated measurements. The library must not be used for live data until security, persistence, permission and regulatory requirements are qualified.
