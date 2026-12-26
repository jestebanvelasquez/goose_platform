# Proposal

## Why

`add-audit-inspector` writes only a SHA-256 of each tool request's arguments to `audit.jsonl`
(decision D-26, from the OWASP Logging Cheat Sheet, "Data to exclude"). A hash proves that
two calls had the same arguments, but it cannot tell the architect **what** the agent did:
which command ran, which file was written, which recipient an email went to. The threat model
v1 flags the audit as weak for repudiation (`docs/threat-model.md`, boundaries 1–3).

The OWASP MCP Security Cheat Sheet, section 10 "Monitoring, Logging & Auditing", which is the
source specific to agent tool calls, says: "Log all MCP tool invocations with full parameters,
user context, and timestamps" and "Redact secrets and PII from logs". The architect decided on
2026-12-22 to follow it (decision D-NN, replaces D-26; ADR-002 consequences).

## What Changes

- Each audit line gains `args`: the tool arguments as a JSON object **after redaction**, and
  `redactions`: how many values were masked. `args_sha256` stays (hash of the original,
  unredacted arguments) so old and new lines remain comparable.
- New redaction step, applied before anything is written: secret-named keys, exact values of
  secret environment variables, known token formats (API keys, GitHub/AWS/Slack/Google tokens,
  JWTs, Bearer headers, PEM private keys, credentials in URLs, `password=`-style assignments
  and CLI flags), e-mail addresses masked partially, and string values truncated at 2,000
  characters.
- The requirement "Raw arguments are never written" is removed and replaced by "Secrets and
  personal data are redacted from recorded arguments".
- Redaction failure is handled like a write failure: the request is denied (fail-closed, D-27).
- `docs/threat-model.md` is updated where it says the audit records only hashes.

Not breaking for readers that ignore unknown fields; lines written before this change keep
only `args_sha256`.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `tool-call-audit`: audit lines record redacted arguments instead of only their hash.

## Impact

- Code: new file `crates/goose/src/security/audit_redact.rs` (declared in `security/mod.rs`),
  edits to `crates/goose/src/security/audit_inspector.rs` and its tests. No new crates
  (`regex`, `once_cell`, `serde_json`, `sha2` are already dependencies of `goose`).
- Docs: `docs/threat-model.md` (audit statements + changelog), `openspec/specs/tool-call-audit/spec.md`
  Purpose line at archive time.
- Out of scope: logging tool **results** or the final decision of each request (DT-11);
  redaction inside goose's other logs or sessions; secrets stored only in the keyring.
- Sources: OWASP MCP Security Cheat Sheet §10, https://cheatsheetseries.owasp.org/cheatsheets/MCP_Security_Cheat_Sheet.html ;
  OWASP Logging Cheat Sheet, "Data to exclude", https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html ;
  NIST SP 800-53 Rev. 5 AU-5 (fail-closed, D-27).
