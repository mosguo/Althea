# Althea Roadmap

This roadmap converts the reconstruction specification into implementation phases that we can reference by ID.

## Naming rule

- Product name: `Althea`
- Phase format: `P{phase}-{item}`
- Example references: `P3-04`, `P6-09`, `P9-02`

## Phase overview

### P0 Requirements Baseline

- `P0-01` Confirm Althea product scope and MVP boundary
- `P0-02` Confirm required screens and modules
- `P0-03` Confirm external integrations for MVP: Google OAuth, Gmail, Outlook
- `P0-04` Confirm language scope: English, Traditional Chinese, Simplified Chinese
- `P0-05` Confirm demo fallback is mandatory
- `P0-06` Confirm phase IDs, acceptance flow, and document conventions

### P1 Project Foundation

- `P1-01` Create target folder layout for `apps/`, `crates/`, `database/`, `docs/`, `scripts/`
- `P1-02` Build React web app scaffold
- `P1-03` Build Rust API scaffold
- `P1-04` Build Rust worker scaffold
- `P1-05` Create shared Rust crates
- `P1-06` Prepare PostgreSQL and Redis environments for local and Zeabur
- `P1-07` Define env/config loading and base documentation
- `P1-08` Add base health/readiness/runtime endpoints
- `P1-09` Define standard build, run, format, and test flows

### P2 Data Layer

- `P2-01` Create migration framework
- `P2-02` Create seed framework
- `P2-03` Implement identity schema
- `P2-04` Implement assistants schema
- `P2-05` Implement conversations, summaries, and memories schema
- `P2-06` Implement connectors and sync state schema
- `P2-07` Implement snapshots and notifications schema
- `P2-08` Implement governance schema
- `P2-09` Implement jobs, schedules, and optional DLQ schema
- `P2-10` Build repositories, queries, domain models, and DTOs
- `P2-11` Create localized demo seed strategy

### P3 Auth And Identity

- `P3-01` Implement auth provider listing
- `P3-02` Implement OAuth begin flow
- `P3-03` Implement Google OAuth callback flow
- `P3-04` Persist users, oauth identities, and sessions
- `P3-05` Implement cookie plus signed session token plus DB session
- `P3-06` Implement auth context API
- `P3-07` Implement organization switching
- `P3-08` Implement logout
- `P3-09` Wire frontend login state and persistence
- `P3-10` Provide demo auth fallback

### P4 Assistants

- `P4-01` Implement assistant catalog API
- `P4-02` Implement definition, version, and instance models
- `P4-03` Implement create assistant instance flow
- `P4-04` Implement upgrade and suspend flows
- `P4-05` Implement work-type and capability-level classification
- `P4-06` Wire Catalog and My Assistants screens
- `P4-07` Add demo assistants data
- `P4-08` Verify assistant acceptance criteria

### P5 Conversations And Memory

- `P5-01` Implement conversation list
- `P5-02` Implement conversation creation
- `P5-03` Implement conversation detail
- `P5-04` Implement send message
- `P5-05` Implement event timeline
- `P5-06` Persist user and assistant message events
- `P5-07` Implement conversation summaries
- `P5-08` Implement memories list and extension hooks
- `P5-09` Wire Conversation UI
- `P5-10` Add demo AI response flow

### P6 Connectors, Snapshots, And Notifications

- `P6-01` Implement connector account listing
- `P6-02` Implement connector authorize, callback, and revoke flows
- `P6-03` Implement Gmail connector MVP
- `P6-04` Implement Outlook connector MVP
- `P6-05` Persist connector token refs and sync states
- `P6-06` Implement connector sync flow
- `P6-07` Generate task snapshots after sync
- `P6-08` Generate briefing snapshots after sync
- `P6-09` Generate notification messages after sync
- `P6-10` Persist job and audit records for sync
- `P6-11` Wire Connectors, Tasks, Briefing, and Notifications UI
- `P6-12` Provide demo sync fallback

### P7 Jobs, Queue, And Worker

- `P7-01` Implement enqueue and process flow
- `P7-02` Implement retry and requeue flows
- `P7-03` Implement queue pause and resume
- `P7-04` Implement concurrency and rate-limit settings
- `P7-05` Implement dead-letter queue
- `P7-06` Implement schedule create and list
- `P7-07` Implement due schedule polling
- `P7-08` Convert due schedules into jobs
- `P7-09` Implement `connector_sync` worker job
- `P7-10` Reserve future jobs for snapshot refresh, notification dispatch, and memory compaction
- `P7-11` Build queue dashboard and runtime metrics
- `P7-12` Implement job details and relations APIs
- `P7-13` Wire Admin queue UI and job drawer

### P8 Governance, Admin, And Health

- `P8-01` Implement health endpoint
- `P8-02` Implement readiness endpoint
- `P8-03` Implement scheduler status endpoint
- `P8-04` Implement approvals API
- `P8-05` Implement audit logs API
- `P8-06` Implement admin summary API
- `P8-07` Implement queue metrics timeline and cards
- `P8-08` Wire Admin page
- `P8-09` Add governance demo data

### P9 Localization And Demo Fallback

- `P9-01` Build frontend i18n structure
- `P9-02` Add English, Traditional Chinese, and Simplified Chinese resources
- `P9-03` Persist locale selection
- `P9-04` Localize UI text
- `P9-05` Localize demo data
- `P9-06` Localize date and time formatting
- `P9-07` Localize jobs, notifications, approvals, and audit text
- `P9-08` Implement automatic demo-mode fallback
- `P9-09` Build end-to-end demo storyline data

### P10 Demo Polish And Final Acceptance

- `P10-01` Refine dashboard wording
- `P10-02` Complete job drawer relations view
- `P10-03` Complete queue charts
- `P10-04` Prepare demo walkthrough
- `P10-05` Prepare demo script
- `P10-06` Refresh README, env example, seeds, and verification checklist
- `P10-07` Execute full acceptance review

Current status:

- Done: `P10-01` to `P10-07`
- Pending: none

## Priority path

Recommended implementation order:

1. `P1`
2. `P2`
3. `P3`
4. `P4`
5. `P5`
6. `P6`
7. `P7`
8. `P8`
9. `P9`
10. `P10`
