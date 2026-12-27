# Design

## Context

`crates/goose/src/security/audit_inspector.rs` (`AuditInspector::inspect`) builds one JSON
line per tool request with `ts`, `session_id`, `tool_request_id`, `tool_name` and
`args_sha256`, buffers the batch and appends it to `audit.jsonl` (mode 0600). If the write
fails, every request in the batch is denied (D-27). Tests in the same file assert that raw
arguments never appear in the file (`test_arguments_are_hashed_not_written`).

The OWASP MCP Security Cheat Sheet §10 asks for full parameters **and** redaction of secrets
and PII. The OWASP Logging Cheat Sheet lists access tokens, passwords, keys and connection
strings as data to be "removed, masked, sanitized, hashed, or encrypted". Together: record the
arguments, but never the secrets inside them.

## Goals / Non-Goals

**Goals:** an operator can read what each tool call did; known secrets never reach the file;
the audit stays fail-closed; old lines stay valid.

**Non-Goals:** perfect secret detection (regex redaction is best-effort, see Risks); logging
tool results or decisions (DT-11); redacting other goose logs.

## Decisions

### D-A New file for redaction
All redaction lives in `crates/goose/src/security/audit_redact.rs`, a pure function
`redact_args(args: &serde_json::Value, env_secrets: &[String]) -> Result<(serde_json::Value, usize), String>`
returning the redacted copy and the number of masked values. New file, so upstream syncs do
not conflict (ADR-001, decision 6). `audit_inspector.rs` collects `env_secrets` once per
`inspect` call and adds `args` and `redactions` to the line.

### D-B Line format
`args` is the redacted JSON object (or `null` for a malformed request); `redactions` is an
integer ≥ 0 (or `null` for a malformed request). `args_sha256` keeps its meaning: SHA-256 of
the **original** arguments as compact JSON, computed before redaction.

### D-C Redaction order (each step counts its replacements)
1. **Secret-named keys.** For any object key at any depth whose lowercase form, with `-` and `_`
   removed, contains one of `password`, `passwd`, `secret`, `token`, `apikey`, `authorization`,
   `cookie`, `credential`, `privatekey`, `accesskey`, `sessionkey`: every **string** inside its
   value becomes `[REDACTED]`. Numbers, booleans and nulls are kept (so `max_tokens: 1000`
   stays).
2. **Exact secret values from the environment.** Values of environment variables whose name
   contains `KEY`, `TOKEN`, `SECRET`, `PASSWORD`, `PASSWD` or `CREDENTIAL` (case-insensitive)
   and whose value is at least 8 characters, replaced inside any string, longest first.
3. **Known token formats** inside any string (ASCII classes only, see D-E):
   - `sk-[A-Za-z0-9_-]{8,}` (OpenAI-style, DeepSeek, Anthropic `sk-ant-…`)
   - `gh[pousr]_[A-Za-z0-9]{20,}` and `github_pat_[A-Za-z0-9_]{20,}`
   - `(AKIA|ASIA)[0-9A-Z]{16}`
   - `xox[abprs]-[A-Za-z0-9-]{10,}`
   - `AIza[0-9A-Za-z_-]{35}`
   - JWT: `eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}`
   - `Bearer <token>` (case-insensitive) → `Bearer [REDACTED]`
   - PEM blocks `-----BEGIN … PRIVATE KEY-----` … `-----END … PRIVATE KEY-----`,
     only when the body has no shell metacharacters (so a fake block cannot hide a command)
   - credentials in URLs: any userinfo, `scheme://user:pass@`, `scheme://:pass@` or
     `scheme://token@` → `scheme://[REDACTED]@`
   - header values inside strings: `Authorization`, `Proxy-Authorization`, `Cookie`, `Set-Cookie`
     followed by `:` → name kept, rest of the value (to the closing quote or end of line)
     `[REDACTED]`, whatever the scheme (`Basic`, `Bearer`, …)
   - assignments whose name contains `password|passwd|pwd|secret|token|api_key|api-key|apikey|access_key|private_key|session_key|credential`
     (so `GITHUB_TOKEN=` too), followed by `=` or `:` and a value, also as a JSON pair inside a
     string (where `authorization` and `cookie` count too); and long CLI flags whose name contains one of those words (`--token`,
     `--access-token`, `--db-password`) followed by `=` or a space and a value, or by the next
     element when the arguments are an array → name kept, value `[REDACTED]`; quoted values are
     masked whole, and a value is the full shell word (`'a'\''b'`, `"a"b`)
   Every match becomes `[REDACTED]` (except where the name is kept as above). A value already
   masked by an earlier step is not counted again.
   (Header, any-userinfo, compound-name and array cases added on 2026-12-26 after the review of
   groups 1 to 3; same option Q1 (a), wider patterns.)
4. **E-mail addresses** (Q2) → first character, `***`, `@` and the full domain:
   `jane.doe@example.com` → `j***@example.com`.
5. **Truncation** (Q3): any string longer than 2,000 characters keeps its first 2,000 and gets
   `…[truncated N chars]`. Truncation runs last so a secret is never cut in half before being
   detected. A truncation is not counted in `redactions`.

### D-D Fail-closed
If redaction cannot run (for example a pattern fails to compile), the request is denied with
the same mechanism as a write failure (`Ok` with `InspectionAction::Deny`, never `Err`, D-27)
and an error-level log event. A unit test compiles every pattern so this cannot ship broken.

### D-E Regex crate features
The workspace declares `regex` with `default-features = false, features = ["std"]`. Before
writing patterns, run `cargo tree -e features -i regex` to see which Unicode features are
actually enabled by feature unification. Write patterns with explicit ASCII classes
(`[A-Za-z0-9]`, `[ \t]`) and avoid `\w`, `\s`, `\d` and `(?i)` unless the needed features are
on; for case-insensitive names use explicit alternatives or lowercase the haystack copy used
for matching.

### D-F Tests
Unit tests in `audit_redact.rs` for each rule (one positive and one negative case each,
including `max_tokens: 1000` kept and a 2,500-character value truncated), plus the existing
inspector tests adapted: `test_arguments_are_hashed_not_written` becomes
`test_arguments_are_recorded_redacted` (the spec scenario with `echo sk-test-SECRET123`).

## Open questions (architect decides; work continues with the recommendation)

**Q1. Which secrets are redacted?**
- (a) Key names + exact environment values + known token formats (D-C steps 1–3). **Recommended:** covers the three ways a secret reaches tool arguments (named field, pasted value, known format). Source: OWASP Logging CS "Data to exclude" lists tokens, passwords and keys.
- (b) Only known token formats: fewer false positives, misses custom secrets.
- (c) Back to hash only: the D-26 behaviour, rejected by the architect on 2026-12-22.

**Q2. Personal data (PII)?**
- (a) Mask e-mail addresses partially (`j***@example.com`). **Recommended:** OWASP MCP §10 says "Redact secrets and PII"; keeping the domain still shows which organisation the agent wrote to. Phone numbers are not masked: digit runs in commands and code would produce false positives (debt).
- (b) No PII masking: the log is local and owner-only (0600), but it departs from the source.
- (c) Mask e-mails fully (`[EMAIL]`): safest, loses the forensic value.

**Q3. Long values (for example a whole file written by `text_editor`)?**
- (a) Truncate strings at 2,000 characters with a marker. **Recommended:** keeps the log readable and limits how much file content lands in it; `args_sha256` still covers the full original.
- (b) No limit: full fidelity, the log grows with every file write and holds copies of files.
- (c) 500 characters: smaller log, often cuts commands that matter.

## Decisions taken
Provisional (2026-12-22): Q1 (a), Q2 (a), Q3 (a), the recommended options, because the architect asked to follow the canonical recommendation. Confirm or change them with the change's authorisation; until then the implementation follows (a)/(a)/(a).

## Risks / Trade-offs

- **Regex redaction is best-effort.** A secret in an unknown format, not named and not in the
  environment will be written. Mitigations: mode 0600 (D-32), the file never leaves the Mac,
  and the secrets broker of F6 removes most secrets from the agent's reach. Recorded as debt.
- **Secrets stored only in the keyring** (not in environment variables) are not matched
  exactly. Debt, paid with the F6 broker.
- **Larger log.** Bounded per value by Q3.
- **Hash of the original** still exists; for low-entropy secrets a hash can be brute-forced.
  Accepted: the same was true under D-26.

## Migration Plan

No migration. Existing lines keep `args_sha256` only; readers treat a missing `args` as
"recorded before update-audit-redacted-args". Rollback: revert the PR.
