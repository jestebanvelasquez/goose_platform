# Tasks

Scope: touch only `docs/adr/` and this change folder. Documentation only. Never run `git push`.

## 1. ADRs

- [x] 1.1 Create `docs/adr/` with the approved texts of `README.md`, `0001-fork-and-upstream-sync.md`, `0002-rust-core-and-python-mcp-servers.md` and `0003-agent-factory.md`, verbatim.
- [x] 1.2 Replace every `D-NN` placeholder with the decision id the orchestrator gives (next free ids in `docs_pathv3/02-decisiones.md`).
- [x] 1.3 Check every code path cited in the ADRs exists on `platform` (`crates/goose/src/tool_inspection.rs`, `crates/goose/src/agents/services.rs`, `crates/goose/src/security/audit_inspector.rs`, `scripts/platform/upstream-sync.sh`, `docs/upstream-sync.md`, `docs/threat-model.md`). Report any that moved; do not edit the ADR text beyond the path.
- [x] 1.4 Verify every external link in the ADRs returns HTTP 200 (or note it in `summary.md` if the sandbox has no network for that host).

## 2. Verification

- [x] 2.1 `openspec validate add-f0-adrs --strict` passes.
- [x] 2.2 Each ADR has the sections Status, Context, Decision, Alternatives considered, Consequences, Sources, and at least one source URL (spec "Minimum content").
