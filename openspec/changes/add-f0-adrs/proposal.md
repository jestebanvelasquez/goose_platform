# Proposal

## Why

Path v3 (phase F0) requires three Architecture Decision Records before the phase closes:
ADR-001 (fork and upstream sync), ADR-002 (what goes in Rust inside the fork and what in
Python MCP servers) and ADR-003 (the agent factory). Today the fork has only the decision
log `D-01`…`D-46` outside the repository; nothing in the fork tells a new reader why it is a
fork, where new code belongs, or how changes are produced.

## What Changes

- New folder `docs/adr/` with `README.md` (format and index) and three ADRs:
  - `0001-fork-and-upstream-sync.md`
  - `0002-rust-core-and-python-mcp-servers.md`
  - `0003-agent-factory.md`
- The ADR texts were drafted on 2026-12-22 and approved by the architect; they are added
  verbatim, with decision ids D-47 to D-49 filled in.
- Out of scope: any edit to `AGENTS.md` or other upstream files (ADR-001, decision 6).

No Rust, TypeScript, Cargo, `.github/` or `ui/desktop` changes. Documentation only.

## Capabilities

### New Capabilities
- `architecture-decisions`: where the fork records its architectural decisions and the
  minimum content of each record.

### Modified Capabilities
<!-- none -->

## Impact

- Files: `docs/adr/README.md`, `docs/adr/0001-*.md`, `docs/adr/0002-*.md`, `docs/adr/0003-*.md`,
  `openspec/changes/add-f0-adrs/`.
- Shipping: no protected paths, so the ship-agent can open the PR.
- Sources: Michael Nygard, "Documenting Architecture Decisions" (2011),
  https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions ; path v3, F0
  "Proyecto"; the sources cited inside each ADR.
