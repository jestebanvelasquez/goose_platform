# Tasks

Scope: touch only `crates/goose/src/security/audit_redact.rs` (new), `crates/goose/src/security/mod.rs` (one `mod` line), `crates/goose/src/security/audit_inspector.rs`, `docs/threat-model.md` and this change folder. No other Rust file, no `Cargo.*`, no `.github/`, no `ui/desktop`. No web search and no questions (nobody can answer them). Experiments only inside a `mktemp -d` directory under `$TMPDIR`; never stage, commit or run `git init`. Never run `git push`.

## 1. Redaction module

- [x] 1.1 Run `cargo tree -e features -i regex -p goose` and write the enabled regex features in `summary.md`; choose pattern syntax per design D-E.
- [x] 1.2 Create `crates/goose/src/security/audit_redact.rs` with `redact_args` per design D-A and the order of D-C (keys, environment values, token formats, e-mail per Q2, truncation per Q3). Patterns compiled once (`once_cell::sync::Lazy`) and a function that reports a compile error instead of panicking (D-D). Declare it in `security/mod.rs`.
- [x] 1.3 Unit tests in `audit_redact.rs`: one positive and one negative case per rule of D-C, `max_tokens: 1000` kept, nested objects and arrays, a 2,500-character value truncated after redaction, and a test that compiles every pattern.

## 2. Inspector

- [x] 2.1 In `AuditInspector::inspect`, collect the environment secret values once per call, compute `args_sha256` from the original arguments, then add `args` and `redactions` from `redact_args` (design D-B). Malformed requests: all four fields `null`.
- [x] 2.2 If redaction reports an error, deny every request of the batch exactly like a write failure (D-27, `Ok` + `Deny`, error log), and write nothing.
- [x] 2.3 Replace `test_arguments_are_hashed_not_written` with `test_arguments_are_recorded_redacted` (spec scenario "Secret-looking argument is redacted, the rest is kept"); update `test_records_two_requests_and_preserves_existing_lines` and `test_malformed_request_is_recorded_with_nulls` for the new fields; add inspector-level tests for the "Secret-named key", "Environment secret value" (set and remove the variable inside the test) and "Redaction failure denies the request" scenarios.

## 3. Docs

- [x] 3.1 `docs/threat-model.md`: every statement that the audit records only a hash of the arguments (section 3.1 table row `audit`, boundaries 1–3 Repudiation bullets) now says it records redacted arguments plus the hash; add a changelog entry "v1.1 (2026-12-xx): audit records redacted arguments (update-audit-redacted-args)".
- [ ] 3.2 At archive time, change the Purpose of `openspec/specs/tool-call-audit/spec.md` to: "Keep a durable, append-only record of every tool request the agent makes, with its arguments redacted of secrets and personal data, so an operator can reconstruct what the agent did in a session and gate selected tools behind approval."

## 4. Verification

- [ ] 4.1 Quick gate per round; full gate once (fmt, clippy `-D warnings`, nextest suite, doc-tests) with no new failures against the baseline.
- [ ] 4.2 Real session (architect, one block): run goose with a shell command containing a fake key (`echo sk-test-FAKEKEY12345`) and an e-mail address; paste the resulting `audit.jsonl` line into `summary.md`. It shows the command with `[REDACTED]`, the masked e-mail and no fake key.
- [ ] 4.3 `openspec validate update-audit-redacted-args --strict` passes.
