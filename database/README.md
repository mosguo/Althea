# Althea Database Assets

- `migrations/`: SQL migrations applied by the Rust API on startup
- `seeds/`: SQL seed files for local and demo environments

Current Phase 2 coverage:

- `P2-01` migration framework in `database/migrations`
- `P2-02` seed framework in `database/seeds`
- `P2-03` identity schema
- `P2-04` assistants schema
- `P2-05` conversations and memories schema
- `P2-06` connectors, snapshots, and notifications schema
- `P2-07` governance schema
- `P2-08` jobs and schedules schema
- `P2-09` optional queue metrics and dead-letter schema
- `P2-10` shared domain models, DTOs, errors, queries, and repository scaffolds
