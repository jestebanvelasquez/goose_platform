# ADR-002: Controls live in the Rust core; capabilities live in Python MCP servers

- **Status:** Accepted
- **Date:** 2026-12-22
- **Deciders:** the architect (black_hole)
- **Related decisions:** D-47 (this criterion), D-02, D-06, D-13, D-16, D-26 (replaced by D-48), ADR-001; `docs/threat-model.md`

## Context

D-02 fixed the stack: a core in Rust and agents/extensions in Python. Every new piece of
the platform now needs a home, and the choice has two costs:

- **Security:** a control placed outside the path every tool call takes can be bypassed.
- **Upstream sync (ADR-001):** every Rust edit inside the fork widens the conflict surface;
  a new MCP server does not touch the fork at all.

goose already acts as an MCP **host**: it loads extensions over stdio and HTTP, routes every
tool request through `crates/goose/src/tool_inspection.rs` (the inspector chain registered in
`crates/goose/src/agents/services.rs::create_tool_inspection_manager`), and feeds tool results
back to the model. The threat model v1 found that no inspector reads tool results
(`docs/threat-model.md` §3) and that local MCP servers run with the user's privileges.

The canonical sources do not talk about languages; they talk about **host versus server**,
and they agree:

- MCP specification (architecture, 2025-11-25): the host "Enforces security policies and
  consent requirements"; servers "should not be able to read the whole conversation, nor
  'see into' other servers". The overview adds "Hosts must obtain explicit user consent before
  invoking any tool" and says the protocol itself cannot enforce these principles.
- MCP, "Local server security": "The stdio transport is not a sandbox"; isolation is "the
  responsibility of the host application"; process isolation is "the single highest-leverage
  mitigation"; configuration allowlists are only "cooperative boundaries".
- OWASP MCP Security Cheat Sheet: treat each server as "an untrusted, independent security
  domain"; sandbox local servers; pin tool definitions by hash; least privilege per server;
  enforce authorization "in trusted application code"; treat every tool response as untrusted.
- CaMeL and "Design Patterns for Securing LLM Agents against Prompt Injections": policies are
  enforced by ordinary software outside the LLM, which tracks data provenance; the quarantined
  LLM "cannot use any tools".

## Decision

A piece goes in the **Rust core inside the fork** when it decides, approves, records or
isolates. A piece goes in a **Python MCP server** when it is a replaceable capability that
talks to the outside world.

1. **Rust core (the host):** the inspector chain (audit, Cedar policy, egress allowlist),
   user consent and approvals, verification of pinned tool definitions, data provenance
   tracking, the step journal, provider fallback, principal delegation for subagents, and
   **launching each MCP server inside its own OS sandbox** with only the mounts, network and
   secrets it needs.
2. **Python MCP servers (FastMCP):** connectors and domain capabilities (email, calendar,
   GitHub issues, memory with provenance, ports of the course harness). Each runs with least
   privilege, read-only at the data source where possible, and the core treats its tool
   definitions and results as untrusted.
3. **Quarantined LLM** (CaMeL dual-LLM pattern) may be a Python MCP server, but it exposes no
   tools of its own and only transforms text; the core decides what its output may influence.

Tie-breaker for a piece that fits both: if bypassing it would let untrusted content trigger
a consequential action, it goes in the core.

## Alternatives considered

| Option | Why not |
|---|---|
| Everything in Rust inside the fork | One language, but every connector widens the fork and the weekly conflict surface (ADR-001). |
| Everything in Python, including controls | Faster to write, but controls would sit outside goose's tool-call path, where the model or a server can route around them. |
| Connectors in Rust inside upstream's `goose-mcp` crate | Mixes fork code into an upstream crate; conflicts on every sync. |
| Controls inside each MCP server only | The MCP spec puts policy and consent in the host; a server cannot see other servers or the conversation, so it cannot enforce cross-server rules. OWASP keeps server-side authorization as an extra layer, not a replacement. |

## Consequences

- **Gap to close in the core:** tool results re-enter the conversation uninspected
  (threat model §3). Inspecting or labelling results is core work (F6), not server work.
- **Isolation is the host's job:** F5 adds pinning by hash and a token broker; F6 adds the
  OS sandbox (Seatbelt, bubblewrap/Landlock) and must apply it to MCP server processes too,
  not only to the shell.
- **Audit log follows OWASP MCP §10:** "Log all MCP tool invocations with full parameters"
  together with "Redact secrets and PII from logs". Decided on 2026-12-22 (D-48, replaces the
  hash-only audit of D-26); implemented by the OpenSpec change `update-audit-redacted-args`.
- **Two toolchains in CI:** cargo for the core, Python (uv/pytest) for `mcp-servers/`.
- **Fork stays small:** new connectors add no Rust and no sync conflicts.

## Sources

- MCP specification, Architecture (2025-11-25): https://modelcontextprotocol.io/specification/2025-11-25/architecture
- MCP specification, Overview, Security and Trust & Safety: https://modelcontextprotocol.io/specification/2025-11-25
- MCP, Local server security: https://modelcontextprotocol.io/docs/tutorials/security/local-server-security
- OWASP MCP Security Cheat Sheet: https://cheatsheetseries.owasp.org/cheatsheets/MCP_Security_Cheat_Sheet.html
- Debenedetti et al., "Defeating Prompt Injections by Design" (CaMeL): https://arxiv.org/abs/2503.18813
- Beurer-Kellner et al., "Design Patterns for Securing LLM Agents against Prompt Injections": https://arxiv.org/abs/2506.08837
- goose code: `crates/goose/src/tool_inspection.rs`, `crates/goose/src/agents/services.rs`
