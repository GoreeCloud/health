# Repository engineering guidance

| Document control | Value |
|---|---|
| Internal document revision | rev.1 |
| External document version | 1.0.0 |
| Last edited | 2026-12-09T22:13:16+00:00 |
| Status | Active for development candidates |
| Canonical location | GoreeCloud/health/AGENTS.md |

Use Rust 1.85.0; cargo fmt --all -- --check; cargo clippy --workspace --all-targets --locked -- -D warnings; cargo test --workspace --locked; cargo run --locked -p gc-health -- demo. The initial core is dependency-free and synthetic-only. No real health data, credentials, private infrastructure or proprietary datasets in code, tests, public issues or logs. Use reviewed feature branches/PRs. Preserve existing history and license notices. Review scope, source/license provenance, privacy, security and regression tests. No production deployment or clinical claims without qualification. GitHub owns source; the canonical private project dossier owns planning. Record exact source/test evidence, unimplemented boundaries and known limitations. All six applicable MIPS remain unqualified.
