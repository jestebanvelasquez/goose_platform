# Summary

## 1.1 Regex features enabled (design D-E)

Ran `cargo tree -e features -i regex -p goose` (2026-12-26). Feature unification in the
`goose` build graph enables the following `regex` features:

- `std` — pulled directly by `goose`, `oi-kit-agent`, `oi-kit-provider-types`.
- `default` — pulled by `jsonschema`, `tiktoken-rs`, `wiremock`; this expands to
  `perf` + `unicode` + `std`.
- `perf` and its sub-features `perf-backtrack`, `perf-cache`, `perf-dfa`, `perf-inline`,
  `perf-literal`, `perf-onepass`.
- `unicode` and its sub-features `unicode-age`, `unicode-bool`, `unicode-case`,
  `unicode-gencat`, `unicode-perl`, `unicode-script`, `unicode-segment` — via `default`
  and directly via `oi-kit-provider-types` / `oi-kit-agent`.

So Unicode-aware regex is available: `\w`, `\s`, `\d`, `(?i)` and Unicode case folding all
work today.

## Pattern syntax choice

Per D-E the patterns avoid relying on feature unification: they use explicit ASCII classes
(`[A-Za-z0-9]`, `[A-Za-z0-9_-]`, `[ \t]`, `[0-9A-Z]`) and no `\w`, `\s` or `\d`. The only
case-insensitive matches are `Bearer` and the assignment names (`password`, `token`, …);
these use the `(?i)` inline flag, which is enabled (`unicode-case` is on) and folds only
ASCII for these all-ASCII names. Key-name matching (D-C step 1) is done by lowercasing and
stripping `-`/`_` in Rust, not in the regex.
