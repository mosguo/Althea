# Althea Demo Walkthrough

This walkthrough is the presentation path for `P10-04`.

## Goal

Show that Althea can tell one consistent product story across assistants, conversations, connectors, queue operations, and governance, even when external dependencies are unavailable.

## Recommended flow

1. Open `Dashboard`
2. Open `Assistant Catalog`
3. Open `Conversation`
4. Open `Connectors`
5. Open `Tasks`
6. Open `Briefing`
7. Open `Notifications`
8. Open `Admin`

## Presenter notes

### 1. Dashboard

- Confirm the current auth state and whether demo mode is active.
- Point out the KPI cards for assistants, conversations, queue health, and notifications.
- Use the walkthrough card to frame the remaining demo.

### 2. Assistant Catalog

- Show the available assistant definitions.
- Create an assistant instance if the environment is in demo mode or if no live instance exists yet.
- Mention work type and capability level as product taxonomy, not just technical metadata.

### 3. Conversation

- Select an existing thread or create a new one.
- Send a message that includes `remember:` to demonstrate summary and memory updates.
- Show the timeline, summary block, and memory panel together.

### 4. Connectors

- Show connected accounts or demo fallback accounts.
- Trigger one sync and explain that this produces downstream work surfaces.

### 5. Tasks / Briefing / Notifications

- Open `Tasks` to show the generated task snapshot.
- Open `Briefing` to show the condensed narrative view.
- Open `Notifications` to show the user-facing sync result.

### 6. Admin

- Review approvals and recent audit activity.
- Use the queue metrics section to show throughput and queue depth over time.
- Select a recent job and call out the relation cards for connector, task snapshot, briefing snapshot, and notification.
- Close by showing queue settings and operational readiness.

## Fallback message

If a live dependency is unavailable, explicitly say:

`Althea is currently demonstrating in demo fallback mode, but the same surfaces and workflow remain available for product review.`
