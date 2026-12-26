# ADR-001: Build on a fork of goose and keep it in sync with upstream by merge

- **Status:** Accepted
- **Date:** 2026-12-22
- **Deciders:** the architect (black_hole)
- **Related decisions:** D-05, D-07, D-45, D-46, D-49 (`docs_pathv3/02-decisiones.md`); runbook `docs/upstream-sync.md`; spec `openspec/specs/upstream-sync/`

## Context

The goal is a personal AI automation platform: a Rust core that runs agents with strong
controls, and extensions that connect it to email, calendar, projects and the computer.
Writing that core from scratch (plan v1, D-05) would spend most of the 28-week path on
plumbing that already exists in open source.

`aaif-goose/goose` (Rust, Apache-2.0, hosted by the Agentic AI Foundation of the Linux
Foundation) already provides the agent loop, providers, MCP extensions, sessions, recipes,
a scheduler, OTLP telemetry and a tool-inspection chain. It is active: on 2026-12-20 upstream
`main` was 41 commits ahead of the fork after four days.

Two forces pull against each other:

1. The fork must change goose phase by phase (inspectors, journal, policy engine, sandbox).
2. Upstream keeps moving, and every local edit to an upstream file is a future merge conflict.

The fork's branch `platform` is public and protected: CI is required and force-push is
forbidden.

## Decision

1. **The platform is a fork of `aaif-goose/goose`.** The fork is
   `jestebanvelasquez/goose_platform`; the working branch is `platform`. `origin` is the
   fork; `upstream` is `aaif-goose/goose` and is read-only (no pushes, ever).
2. **Sync by merge, never by rebase.** `scripts/platform/upstream-sync.sh` creates
   `sync/upstream-YYYYMMDD` from `platform`, merges `upstream/main` into it, and stops on
   conflicts. The sync branch runs the full gate and reaches `platform` through a PR merged
   with a **merge commit** (no squash, no rebase).
3. **Track `upstream/main`,** not release tags (the `v1.x` tags live on release branches).
4. **Cadence:** weekly, when the architect says "sync". Automation of the cadence is deferred.
5. **CI on Linux is the arbiter** for upstream tests that fail only inside the local sandbox:
   they join the local baseline once Platform CI passes on the sync PR (D-46).
6. **Minimise the conflict surface:** new behaviour goes in new files (for example
   `crates/goose/src/security/audit_inspector.rs`); an upstream file is edited only when the
   change cannot be expressed otherwise, and the proposal says why.

## Alternatives considered

| Option | Why not |
|---|---|
| Own core from scratch (D-05) | Months of plumbing before any platform feature; replaced by D-07. |
| Other base agents: ZeroClaw, IronClaw, OpenFang | ZeroClaw ~1.34 M lines in crates (too big to own); IronClaw merged 1 PR in 61 days (Sep–Nov 2026); OpenFang is pre-1.0 and asks users to pin a commit (D-07). |
| Weekly rebase of `platform` onto upstream | Rewrites published history; `platform` forbids force-push. Pro Git, "The Perils of Rebasing". |
| Squash the upstream range into one commit | Loses upstream authorship and makes the next merge base wrong. |
| Follow upstream release tags | Tags live on release branches, not on `main`; fixes would arrive late. |
| Use goose unmodified, contribute everything upstream | The platform needs controls upstream may not want; contributions remain a goal (F10). |

## Consequences

- **Positive:** the path starts from a working agent; upstream fixes arrive weekly; history
  is never rewritten, so every PR and review link stays valid.
- **Negative:** `platform` history shows merge commits instead of a straight line. Each sync
  costs a gate run and, sometimes, a conflict round.
- **Rule for every change:** prefer new files and registration points over edits to upstream
  files (example: D-31 rejected editing `tool_approval.rs`).
- **Shipping:** the sync script lives in `scripts/platform/`, a path the ship-agent refuses
  (D-44), so the architect ships those PRs with `scripts/platform/ship.sh` from his terminal.
- **Debt:** DT-23 (upstream tests that fail only in the sandbox).

## Sources

- Pro Git, "Rebasing — The Perils of Rebasing": https://git-scm.com/book/en/v2/Git-Branching-Rebasing
- GitHub Docs, "Syncing a fork": https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/working-with-forks/syncing-a-fork
- goose repository: https://github.com/aaif-goose/goose
- Evidence: first sync, 41 upstream commits, clean merge, PR #3 (`e092be893`) green on Platform CI.
