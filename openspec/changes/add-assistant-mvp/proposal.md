# Proposal

## Why

The architect wants a working assistant to use every day as soon as possible, instead of finishing phases F1–F9 first ("I learn more using it daily than building it"). On 2026-12-27 he chose the "assembled MVP" (`/mnt/project-files/informes/mvp-ensamblado.md`): put together pieces that already exist and are trusted, with no Rust changes, and let the later phases follow real use.

Upstream goose (synced into `platform`) already ships the Telegram gateway, recipes, OAuth for remote MCP servers with a pre-registered client (`client_id`, `client_secret_key`, `scopes` in `oi_kit_agent::extension::ExtensionConfig::StreamableHttp`), turn limits and an isolated profile root (`GOOSE_PATH_ROOT`). Google runs official remote MCP servers for Gmail and Calendar with read-only scopes. Anthropic's `sandbox-runtime` (`srt`, Apache 2.0) enforces a domain allowlist and write limits on any process at the OS level.

## What Changes

A new top-level folder `mvp/` (configuration as code, Spanish docs for the architect) that turns those pieces into one assistant:

- **Isolated goose profile** (`GOOSE_PATH_ROOT=~/.goose-mvp`) rendered from a template: provider DeepSeek, Gmail and Calendar as `streamable_http` extensions with read-only scopes and a pre-registered OAuth client, every platform extension disabled (no `developer` shell, no `Extension Manager`, no `summon`, no `analyze`), turn limits, telemetry off, Telegram allowlist of one user.
- **`srt` policy** (`mvp/srt/srt-settings.json`): network allowed only to the model API, Telegram and Google's MCP/OAuth hosts; writes allowed only inside the profile root; reads of credentials and code folders denied.
- **Two recipes**: `resumen-matutino` (mail of the last 24 h plus today's agenda) and `prepara-mi-semana` (next 7 days). Both treat mail content as untrusted data.
- **Scripts** (`mvp/bin/`): setup (secrets in the macOS keychain, typed by the architect), one-time Google login outside the sandbox, a launcher that always runs goose inside `srt`, the Telegram gateway, and the scheduled summaries delivered to the architect's own Telegram chat.
- **launchd agents**: gateway always on; morning summary at 07:00 daily; weekly plan on Sunday at 18:00.
- **Checks** (`mvp/pruebas/`): sandbox check (blocked host, blocked write, blocked credential read, allowed hosts) and a manual mail prompt-injection test.

No Rust, TypeScript, `Cargo.*`, `.github/` or `ui/` changes. Not breaking. Nothing writes outside the user's machine except the summary to the architect's own Telegram chat.

## Capabilities

### New Capabilities
- `assistant-mvp`: the read-only daily assistant: what it can reach, how it is isolated, how it is started, scheduled and checked.

### Modified Capabilities
<!-- none -->

## Impact

- Files: `mvp/**`, `openspec/changes/add-assistant-mvp/**`.
- Runtime on the architect's Mac: `srt` (`npm i -g @anthropic-ai/sandbox-runtime@0.0.84`, installed by him), a goose binary (the fork's release build or the upstream release), three LaunchAgents under `~/Library/LaunchAgents/`.
- Accounts: a Google Cloud project in personal mode with the Gmail and Calendar MCP services, an OAuth client, and a Telegram bot. The architect creates them; no agent sees the secrets.
- Plan: covers the read-only part of F3.3/F3.4, F5.1, F6.2 (egress that blocks) and F9.1 now; F1.3 budget stays prepaid balance + turn limits; writing actions wait for F4 and F6.
