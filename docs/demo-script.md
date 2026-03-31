# Althea Demo Script

This script is the presenter-facing companion for `P10-05`.

## Opening

`Today we are walking through Althea, a Rust-first assistant platform that keeps the same product story available even when live dependencies are unavailable.`

## Scene 1: Dashboard

`We start on the dashboard. This view tells us whether we are in live mode or demo fallback, shows queue health, and highlights the key product surfaces we will visit next.`

`The important point here is that readiness, queue health, and user-facing work surfaces are all visible in one place.`

## Scene 2: Assistant Catalog

`Next we open the Assistant Catalog. These assistants are organized by work type and capability level, which lets us explain the product in terms of user jobs, not just backend entities.`

`From here we can create or reuse an assistant instance and move directly into a working conversation flow.`

## Scene 3: Conversation

`In Conversation, Althea keeps a timeline, rolling summary, and memory panel together.`

`When I send a new message, the thread updates, the summary is refreshed, and memory can be captured for future context.`

`This is the moment where we show that assistant interaction is more than chat; it becomes durable working context.`

## Scene 4: Connectors

`Now we move into Connectors. This is where Gmail and Outlook accounts are authorized and synced.`

`For the demo, even if live connector APIs are unavailable, the same product surfaces remain available through demo fallback so the workflow is still reviewable.`

## Scene 5: Tasks, Briefing, Notifications

`A connector sync generates downstream work surfaces.`

`Tasks shows operational follow-ups, Briefing gives us the condensed narrative, and Notifications shows the user-facing sync result.`

`This is the clearest example of one action producing multiple useful outputs across the product.`

## Scene 6: Admin

`We finish in Admin. Here we can review approvals, audit activity, queue metrics, and the selected job's downstream relations.`

`The relation cards show how one queue job connects to the originating connector, generated task snapshot, generated briefing snapshot, and final notification.`

`That closes the loop from user action to system work to visible business output.`

## Fallback line

If live services are unavailable, use:

`We are currently presenting in demo fallback mode, but the workflow and product story remain the same, which lets us continue evaluating the full experience.`

## Closing

`Althea is now ready for spec-driven feature work on top of a complete MVP scaffold: assistants, conversations, connectors, queue operations, governance, localization, and demo resilience are all in place.`
