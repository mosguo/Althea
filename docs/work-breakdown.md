# Althea Work Breakdown

This document groups the roadmap into communication-friendly workstreams.

## WS1 Platform And Architecture

- `P1-01` to `P1-09`
- `P2-01` to `P2-11`

Outcome:
Althea has a stable multi-app foundation, configuration model, database schema, repositories, and seed strategy.

## WS2 Identity And Session

- `P3-01` to `P3-10`

Outcome:
Althea supports Google OAuth, session persistence, organization switching, and demo auth fallback.

## WS3 Assistants And Core User Flow

- `P4-01` to `P4-08`
- `P5-01` to `P5-10`

Outcome:
Users can browse assistants, create assistant instances, create conversations, send messages, and view event timelines.

## WS4 External Sync And Work Surfaces

- `P6-01` to `P6-12`

Outcome:
Connector sync produces snapshots and notifications while keeping demo sync available.

## WS5 Queue, Worker, And Operations

- `P7-01` to `P7-13`
- `P8-01` to `P8-09`

Outcome:
Althea can schedule and process jobs, expose health and readiness, and provide an admin control surface.

## WS6 Localization And Demo Readiness

- `P9-01` to `P9-09`
- `P10-01` to `P10-07`

Outcome:
The product is presentation-ready in three languages and can still tell a coherent product story when external dependencies are unavailable.

## Acceptance mapping

- Auth acceptance: `P3`
- Assistant acceptance: `P4`
- Conversation acceptance: `P5`
- Connector acceptance: `P6`
- Snapshot and notification acceptance: `P6`
- Jobs and queue acceptance: `P7`
- Admin acceptance: `P8`
- Demo acceptance: `P9` and `P10`

## Communication rule

When discussing scope, use one of these forms:

- Single item: `P6-09`
- Small batch: `P4-01` to `P4-04`
- Workstream: `WS3`

Examples:

- "先做 `P3-01` 到 `P3-05`"
- "接著處理 `WS4`"
- "優先收尾 `P7-11`"
