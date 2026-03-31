# Althea

Althea is a Rust-first web service built with Axum, PostgreSQL, and a Zeabur-friendly deployment flow.

## Stack

- Rust 1.87+
- Axum for HTTP routing
- Tokio for async runtime
- PostgreSQL with `sqlx`
- Dockerfile-based deployment for Zeabur

## Project structure

- `apps/web`: React + Vite front-end scaffold
- `apps/api`: Rust API service
- `apps/worker`: Rust worker scaffold
- `crates/core`: shared runtime config and future domain primitives
- `crates/db`: shared SQL queries and repository layer
- `crates/services`: shared application service layer
- `database/migrations`: SQL migrations
- `database/seeds`: SQL seed assets
- `docs/roadmap.md`: phased implementation roadmap for Althea
- `docs/work-breakdown.md`: communication-friendly work item grouping
- `docs/demo-walkthrough.md`: recommended live demo flow
- `docs/demo-script.md`: presenter-facing demo script
- `docs/acceptance-review.md`: current acceptance review record

## Local development

1. Copy `.env.example` to `.env`
2. Start PostgreSQL
3. Run the app

```bash
docker compose up -d
cargo run --manifest-path apps/api/Cargo.toml
```

The API server listens on `0.0.0.0:${PORT}` and falls back to `8080`.

## App entrypoints

```bash
cargo run --manifest-path apps/api/Cargo.toml
cargo run --manifest-path apps/worker/Cargo.toml
```

```bash
cd apps/web
npm install
npm run dev
```

PowerShell helpers:

```powershell
.\scripts\dev.ps1
.\scripts\check.ps1
.\scripts\seed.ps1
```

## Endpoints

- `GET /` returns the landing page
- `GET /api/auth/providers` returns OAuth provider availability
- `GET /api/auth/context` returns the current signed-in user context
- `POST /api/auth/switch-organization` updates the active organization for the current session
- `POST /api/auth/logout` revokes the current session
- `POST /api/auth/oauth/begin` returns the Google authorization URL
- `GET /api/auth/oauth/callback/google` completes Google OAuth and issues a signed session token
- `GET /api/connectors/providers` returns Gmail and Outlook connector availability
- `GET /api/connectors` lists the current user's connector accounts
- `GET /api/connectors/notifications` returns the latest sync-generated notifications
- `GET /api/connectors/tasks/latest` returns the latest task snapshot for the current user
- `GET /api/connectors/briefing/latest` returns the latest briefing snapshot for the current user
- `POST /api/connectors/authorize` returns the OAuth authorization URL for a connector provider
- `GET /api/connectors/callback/:provider` completes connector OAuth and stores connector credentials
- `POST /api/connectors/:connector_account_id/sync` runs the connector sync flow and generates snapshots
- `PATCH /api/connectors/:connector_account_id/revoke` revokes a connector account
- `GET /api/assistants/catalog` returns the assistant catalog
- `GET /api/assistants/catalog/:assistant_definition_id` returns assistant definition detail with default version
- `GET /api/assistant-instances` lists the current user's assistant instances
- `POST /api/assistant-instances` creates an assistant instance
- `PATCH /api/assistant-instances/:assistant_instance_id/upgrade` upgrades an assistant instance
- `PATCH /api/assistant-instances/:assistant_instance_id/suspend` suspends an assistant instance
- `GET /api/conversations` lists the current user's conversations
- `POST /api/conversations` creates a conversation
- `GET /api/conversations/:conversation_id` returns conversation detail and current events
- `GET /api/conversations/:conversation_id/timeline` returns the ordered event timeline for a conversation
- `POST /api/conversations/:conversation_id/messages` appends a user message event
- `GET /api/memories` lists user memories and memory-hook outputs
- `GET /api/queue/jobs` lists recent queue jobs
- `GET /api/queue/dashboard/:queue_name` returns queue dashboard cards, settings, metrics, and recent jobs
- `GET /api/queue/jobs/:job_id` returns job relation details for the selected job
- `POST /api/queue/jobs` enqueues a new job
- `POST /api/queue/jobs/process-next` claims and processes the next queued job
- `POST /api/queue/jobs/:job_id/requeue` requeues a specific job
- `POST /api/queue/jobs/requeue-failed` bulk requeues failed jobs for a queue
- `GET /api/queue/dead-letter` lists dead-letter jobs
- `GET /api/queue/schedules` lists schedules
- `POST /api/queue/schedules` creates a schedule
- `POST /api/queue/schedules/poll-due` polls due schedules and enqueues jobs
- `GET /api/queue/settings/:queue_name` returns queue settings
- `PATCH /api/queue/settings/:queue_name` updates pause, concurrency, and rate-limit settings
- `GET /api/governance/scheduler` returns scheduler and worker execution status for a queue
- `GET /api/governance/admin-summary` returns admin cards, queue metrics timeline, recent jobs, and recent audit activity
- `GET /api/governance/audit-logs` lists recent audit events for the active organization
- `GET /api/governance/approvals` lists approval records for the active organization
- `POST /api/governance/approvals` creates a pending approval request
- `PATCH /api/governance/approvals/:approval_id` marks an approval as approved or rejected
- `GET /api/health` returns service, database, and scheduler health
- `GET /api/ready` returns readiness status for database and scheduler
- `GET /api/runtime` returns runtime configuration summary
- `GET /api/v1/version` returns service version metadata

## OAuth and connector config

Relevant environment variables:

- `GOOGLE_CLIENT_ID`
- `GOOGLE_CLIENT_SECRET`
- `GOOGLE_REDIRECT_URI` for auth sign-in
- `GOOGLE_CONNECTOR_REDIRECT_URI` for Gmail connector authorization
- `MICROSOFT_CLIENT_ID`
- `MICROSOFT_CLIENT_SECRET`
- `MICROSOFT_REDIRECT_URI` for Outlook connector authorization

## Database

The app connects using `DATABASE_URL` and runs SQL migrations automatically on startup.

Default local connection:

```bash
postgres://postgres:postgres@127.0.0.1:5432/althea
```

Current schema coverage:

- `P2-03` identity tables: organizations, users, memberships, oauth identities, user sessions
- `P2-04` assistant tables: definitions, versions, instances
- `P2-05` conversation tables: conversations, events, summaries, memories
- `P2-06` connector and notification tables: connector accounts, token refs, sync states, snapshots, notification preferences, notification messages
- `P2-07` governance tables: policies, tool policies, approval records, audit logs
- `P2-08` job tables: schedules and jobs
- `P2-09` optional operations tables: queue metrics and dead-letter jobs

Current seed assets:

- `database/seeds/001_bootstrap.sql` creates a demo organization, demo user, membership, assistants, conversation data, connector data, snapshots, notifications, governance records, schedules, jobs, and queue metrics

## Deploy to Zeabur

1. Push this repository to GitHub.
2. In Zeabur, create a new service from the repository.
3. Let Zeabur detect the included `Dockerfile`.
4. Set `DATABASE_URL` to your Zeabur PostgreSQL service connection string.
5. Deploy without changing the start command.

Zeabur will provide the `PORT` environment variable automatically, and the app is already configured to use it.

## Phase 1 status

- `P1-05` Shared Rust crates created
- `P1-06` Local and Zeabur environment/config baselines defined
- `P1-07` Env and runtime config loading centralized in `crates/core`
- `P1-08` Base health, readiness, and runtime endpoints available
- `P1-09` Standard development and verification command flows documented

## Phase 2 status

- `P2-01` Migration framework moved into `database/migrations`
- `P2-02` Seed framework created in `database/seeds`
- `P2-03` Identity schema added
- `P2-04` Assistants schema added
- `P2-05` Conversations and memories schema added
- `P2-06` Connectors, snapshots, and notifications schema added
- `P2-07` Governance schema added
- `P2-08` Jobs and schedules schema added
- `P2-09` Queue metrics and dead-letter schema added
- `P2-10` Shared domain models, DTOs, errors, queries, and repositories added

## Phase 3 progress

- `P3-01` OAuth provider listing added
- `P3-02` OAuth begin flow added
- `P3-03` Google OAuth callback flow added
- `P3-04` User, organization, membership, oauth identity, and session provisioning added
- `P3-05` Signed session token plus cookie session strategy added
- `P3-06` Auth context API added
- `P3-07` Organization switch API added
- `P3-08` Logout API added
- `P3-09` Frontend auth state scaffold and session persistence added
- `P3-10` Demo auth fallback scaffold added

## Phase 4 progress

- `P4-01` Assistant catalog API added
- `P4-02` Definition, version, and instance model flow exposed through shared repositories and services
- `P4-03` Assistant instance create API added
- `P4-04` Assistant instance upgrade and suspend APIs added
- `P4-05` Assistant work type and capability level classifications exposed in the web UI
- `P4-06` Frontend catalog and my assistants views wired to the API and demo fallback data
- `P4-07` Demo assistant catalog, versions, and instances added for offline showcase mode
- `P4-08` Assistant acceptance-ready interaction scaffold added for create, refresh, and suspend flows

## Phase 5 progress

- `P5-01` Conversation list API added
- `P5-02` Conversation create API added
- `P5-03` Conversation detail API added
- `P5-04` Send message API added with persisted user message events
- `P5-05` Conversation timeline API added
- `P5-06` Send message flow now persists both user and assistant message events
- `P5-07` Conversation summary upsert flow added
- `P5-08` Memories list API and initial memory hooks added
- `P5-09` Conversation UI scaffold added with thread list, timeline, summary, and memory panels
- `P5-10` Demo AI response flow added to the web client for offline product walkthroughs

## Phase 6 progress

- `P6-01` Connector account list API added
- `P6-02` Connector authorize, callback, and revoke flows added
- `P6-03` Gmail connector MVP added through Google OAuth and userinfo provisioning
- `P6-04` Outlook connector MVP added through Microsoft OAuth and Graph profile provisioning
- `P6-05` Connector token ref and sync state persistence completed
- `P6-06` Connector sync API added with running and success state transitions
- `P6-07` Task snapshot generation added after sync
- `P6-08` Briefing snapshot generation added after sync
- `P6-09` Sync now creates notification messages tied to generated snapshots
- `P6-10` Sync now records audit logs and completed job records
- `P6-11` Connectors, Tasks, Briefing, and Notifications views added to the web app
- `P6-12` Demo sync fallback added so snapshot and notification flows still work offline

## Phase 7 progress

- `P7-01` Queue enqueue and process-next flow added
- `P7-02` Retry, single-job requeue, and bulk failed-job requeue flows added
- `P7-03` Queue pause and resume controls added through persistent queue settings
- `P7-04` Queue concurrency and rate-limit settings added for API and worker use
- `P7-05` Dead-letter queue insertion and listing added for permanently failed jobs
- `P7-06` Schedule create and list APIs added
- `P7-07` Due schedule polling added to both API and worker loop
- `P7-08` Due schedules now enqueue queue jobs automatically
- `P7-09` Worker now executes `connector_sync` jobs through the connector service
- `P7-10` Future job types reserved: `snapshot_refresh`, `notification_dispatch`, and `memory_compaction`
- `P7-11` Queue dashboard, recent jobs, metric cards, and metric timeline API added
- `P7-12` Job detail relations API added for connector, snapshot, and notification references
- `P7-13` Admin queue dashboard and job drawer wired into the web app

## Phase 8 progress

- `P8-01` Health endpoint expanded with scheduler component status
- `P8-02` Readiness endpoint now validates both database and scheduler access
- `P8-03` Scheduler status API added for queue execution visibility
- `P8-04` Approvals list, create, and decide APIs added with audit logging
- `P8-05` Audit log listing API added
- `P8-06` Admin summary API added for governance and operations overview
- `P8-07` Queue metric cards and timeline exposed through the admin summary payload
- `P8-08` Admin web view upgraded to show governance, scheduler, metrics, jobs, and audit activity
- `P8-09` Governance demo seed and admin fallback data expanded with approvals, policies, and audit storyline records

## Phase 9 progress

- `P9-01` Frontend i18n provider and translation resource structure added
- `P9-02` English, Traditional Chinese, and Simplified Chinese locale resources added
- `P9-03` Locale selection and localStorage persistence added to the web shell
- `P9-04` Primary web shell and major page UI text now respond to locale switching
- `P9-05` Demo fallback content for conversation, connectors, and admin now varies by locale
- `P9-06` Locale-aware date and datetime formatting helpers added to the web app
- `P9-07` Queue, notifications, approvals, and audit surfaces now render locale-aware labels in the web app
- `P9-08` The web shell now keeps a coherent demo-mode fallback path across assistants, conversations, connectors, and governance
- `P9-09` A localized end-to-end demo storyline is now surfaced in the dashboard and admin experience

## Phase 10 progress

- `P10-01` Dashboard wording and information density refined for presentation flow
- `P10-02` Admin job relations view expanded with connector, snapshot, and notification cards
- `P10-03` Queue metrics now render as lightweight chart bars in the web app
- `P10-04` Demo walkthrough prepared in `docs/demo-walkthrough.md`
- `P10-05` Demo presenter script prepared in `docs/demo-script.md`
- `P10-06` README, env example, and verification artifacts refreshed
- `P10-07` Acceptance review recorded in `docs/acceptance-review.md`
