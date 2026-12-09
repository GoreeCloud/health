# GoreeCloud Health

| Document control | Value |
|---|---|
| Internal document revision | rev.2 |
| External document version | 1.0.0 (planning edition) |
| Last edited | 2026-12-09T22:13:16+00:00 |
| Status | Development candidate; no product release |
| Canonical location | GoreeCloud/health/README.md |


*My health. My data. My control.*

GoreeCloud Health is a planned open-source, self-hostable personal health and wellness platform. It will unify fitness, sleep, nutrition, personal health records and supported wearable data with privacy-first synchronization and native clients.

**Status:** Synthetic-only Rust foundation and CLI development candidate; no production application or release. See [foundation scope and commands](docs/FOUNDATION.md). Do not use this repository for clinical decisions or emergency monitoring. No real health data belongs in the repository.

- [Roadmap](docs/ROADMAP.md)
- [Features](docs/FEATURES.md)
- [Objectives](docs/OBJECTIVES.md)
- [License](LICENSE)

Planned foundation: Rust/Axum, SvelteKit/TypeScript, PostgreSQL, encrypted local storage; Kotlin/Compose Android, SwiftUI iOS, native desktop and wearable clients. All provider access and platform support require validation. Local-only and self-hosted modes, optional AI, scoped APIs and full data portability are design goals.
