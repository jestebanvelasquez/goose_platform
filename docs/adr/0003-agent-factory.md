# ADR-003: Every change enters through the agent factory (OpenSpec, Claude Code, opencode, independent evaluator)

- **Status:** Accepted
- **Date:** 2026-12-22
- **Deciders:** the architect (black_hole)
- **Related decisions:** D-19 to D-25, D-28, D-30, D-33 to D-37, D-40, D-42 to D-44, D-49; closes open question P-04

## Context

The architect does not write code (D-19). He writes specs and ADRs and approves by results
(D-21). Code is produced by agents, which creates three risks:

1. **Drift:** without a written spec per change, agents guess intent in a 324k-line codebase.
2. **Self-grading:** a generator that reviews its own work is lenient.
3. **Blast radius:** an implementing agent with shell access runs with the user's privileges.
   opencode's own SECURITY.md says it does not sandbox and recommends a container or VM.

Claude usage is capped, so the orchestrator must read summaries, not logs.

## Decision

1. **Specs:** one OpenSpec change per capability (`proposal.md`, delta specs, `design.md`,
   `tasks.md`), archived into `openspec/specs/` when merged.
2. **Orchestrator:** Claude Code on the architect's Mac, with a strict sandbox
   (`failIfUnavailable: true`, `allowUnsandboxedCommands: false`, credential folders denied).
   Only the architect edits `.claude/settings.json`.
3. **Implementer:** opencode with DeepSeek, always launched from inside that sandbox, with a
   pinned version and no auto-update.
4. **Evaluator:** a different model from the implementer (Kimi), with read-only access to the
   repository, run once per change after the full gate.
5. **Gates by results only:** a quick gate per round (fmt, check, filtered tests) and a full
   gate once (fmt, clippy, the nextest suite, doc-tests), compared against a recorded baseline.
6. **No agent merges or pushes to protected branches.** Agents commit locally; the
   ship-agent (outside the sandbox) pushes a feature branch and opens the PR; the architect
   merges from the GitHub app.
7. **Five architect touchpoints per change:** authorisation, design questions (max 3, with a
   recommendation and a source), commands outside the sandbox, real-world test, merge.

The scripts that run these steps (`run-change.sh` today, factory v3 later) are
implementation details; they may change without a new ADR as long as points 1–7 hold.

## Alternatives considered

| Option | Why not |
|---|---|
| GitHub Spec Kit instead of OpenSpec | Weighted score 3.05 vs 4.65. Spec Kit fits greenfield better, writes 7+ files and ~800 lines per change (OpenSpec ~4 files, ~250 lines) and forces regenerating later phases when correcting mid-change. Kept as plan B; not needed. |
| Same model implements and evaluates | Self-grading; Anthropic recommends a separate evaluator that can be tuned to be sceptical. |
| opencode without a sandbox | Its permission system does not isolate; it would run with the user's privileges. |
| Claude Code implements directly | Consumes the capped Claude budget; loses the generator/evaluator separation. |
| Architect reviews diffs line by line | Contradicts D-21; does not scale to 28 weeks. |

## Consequences

- **P-04 closed:** OpenSpec met its acceptance criteria on the first three changes
  (`add-audit-inspector`, `add-threat-model`, `add-upstream-sync`), all archived and merged.
  Spec Kit is not tried.
- **Observed costs:** the evaluator did not converge on documentation changes until D-43
  set a severity threshold; opencode auto-updated mid-run until pinned (D-37); the sandbox can
  read opencode's `auth.json` (D-30, DT-13, paid in F6 with the secrets broker); goose cannot be
  exercised with real keys inside the sandbox (DT-22).
- **Protected paths** (`.github/`, `.claude/`, `scripts/platform/`, `CODEOWNERS`) are shipped by
  the architect from his own terminal, because the ship-agent refuses them.
- **Metrics per change** (rounds, evaluator FAILs, wall time) feed F1.

## Sources

- Anthropic, "Harness design for long-running application development": https://www.anthropic.com/engineering/harness-design-long-running-apps
- opencode SECURITY.md: https://github.com/anomalyco/opencode/blob/dev/SECURITY.md
- Claude Code sandboxing: https://code.claude.com/docs/en/sandboxing
- OpenSpec, existing projects: https://github.com/Fission-AI/OpenSpec/blob/main/docs/existing-projects.md
- Thoughtworks Technology Radar (OpenSpec in Trial, November 2026)
- Path v3, Library: "OpenSpec frente a Spec Kit" scoring table
