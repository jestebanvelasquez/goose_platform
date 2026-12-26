# Architecture Decision Records

Each ADR records one architecturally significant decision: context, decision, alternatives,
consequences and sources. Format based on Michael Nygard, "Documenting Architecture
Decisions" (2011), plus an alternatives table.

Rules:

- One file per decision: `NNNN-short-title.md`. Numbers are never reused.
- An accepted ADR is not edited in substance. To change a decision, write a new ADR and set
  the old one's status to "Superseded by ADR-NNNN".
- Every ADR cites at least one canonical source (path rule 1).
- Day-to-day decisions stay in the decision log (`D-xx`); an ADR groups the ones that shape
  the architecture.

| ADR | Title | Status |
|-----|-------|--------|
| [0001](0001-fork-and-upstream-sync.md) | Build on a fork of goose and keep it in sync with upstream by merge | Accepted |
| [0002](0002-rust-core-and-python-mcp-servers.md) | Controls live in the Rust core; capabilities live in Python MCP servers | Accepted |
| [0003](0003-agent-factory.md) | Every change enters through the agent factory | Accepted |
