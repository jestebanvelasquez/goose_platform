# Design

## Context

- `platform` at `31dac63` (2026-12-27, F0 closed) already contains the upstream code the MVP relies on:
  - `crates/oi-kit-agent/src/extension.rs::ExtensionConfig::StreamableHttp` with `client_id` (supports `${VAR}`), `client_secret_key` (resolved from env or the secret store) and `scopes`.
  - `crates/goose/src/oauth/mod.rs`: loopback callback on `127.0.0.1`, port from `GOOSE_OAUTH_CALLBACK_PORT` (random when unset), browser opened with `webbrowser::open`.
  - `crates/goose/src/config/paths.rs::Paths`: `GOOSE_PATH_ROOT` moves config, data and state under one folder.
  - `crates/goose/src/gateway/*`: `goose gateway start telegram --bot-token`, pairing codes, `gateway_configs[].allowed_user_ids` allowlist (`manager.rs::saved_allowed_user_ids`), `GOOSE_GATEWAY_MAX_TURNS` (default 5, `handler.rs`). The gateway uses the profile's enabled extensions for its sessions.
  - `crates/goose/src/agents/platform_extensions/mod.rs`: platform extensions enabled by default are `analyze`, `apps`, `Extension Manager`, `scheduler`, `summon`, `developer`, `tom`; `config/migrations.rs` keeps an existing `enabled: false`.
  - `goose schedule` stores jobs, but the jobs only fire inside a long-running goose server (`scheduler/full.rs`); the CLI has no daemon.
- Google Workspace MCP servers (developers.google.com/workspace/guides/configure-mcp-servers, read 2026-12-27): `https://gmailmcp.googleapis.com/mcp/v1`, `https://calendarmcp.googleapis.com/mcp/v1`; read-only scopes `gmail.readonly`, `calendar.calendarlist.readonly`, `calendar.events.readonly`, `calendar.events.freebusy`; personal-mode onboarding in the Cloud console; no dynamic client registration, so a pre-registered client is required.
- `srt` v0.0.84 (github.com/anthropics/sandbox-runtime, README): network allow-only through a host proxy (`network.allowedDomains`), writes denied unless in `filesystem.allowWrite`, reads allowed unless in `filesystem.denyRead`; macOS seatbelt profile already allows `com.apple.SecurityServer` and `com.apple.securityd.xpc` (keychain), not `trustd.agent` unless `enableWeakerNetworkIsolation`; Apple Events and `open` denied unless `allowAppleEvents`.

## Goals / Non-Goals

Goals: a usable assistant within days; the lethal trifecta broken by the OS, not by goose checking itself; every secret typed by the architect; every piece replaceable later by the phase that builds it properly.

Non-Goals: sending mail, creating events or any other write action; provider fallback; budget enforcement in code; running away from the Mac (VM is a later step); changes to the fork's Rust code.

## Decisions

### D-A Configuration as code in `mvp/`, outside the Rust tree
Templates and scripts live in `mvp/`; a setup script renders them into `~/.goose-mvp/`. The Rust gate is not needed for this change (doc/config route of the factory): checks are `shellcheck`, `bash -n`, JSON/YAML parsing, and the sandbox check on a real machine.

### D-B Isolated profile with only two capabilities
`GOOSE_PATH_ROOT=~/.goose-mvp`, so the architect's normal goose config, sessions and secrets are untouched. `extensions:` contains `gmail` and `calendar` (`streamable_http`, read-only scopes) and every platform extension with `enabled: false`. Google's servers list their write tools to anyone (checked 2026-12-27: before any login, `gmail` lists 30 tools including `send_message`, `forward`, `trash_thread`, and `calendar` lists `create_event`, `delete_event`), so each extension also sets `available_tools` to its read tools only (`gmail`: `search_threads`, `get_thread`, `get_message`, `list_labels`; `calendar`: `list_calendars`, `list_events`, `get_event`, `search_events`, `suggest_time`). The scopes stop writes at Google; `available_tools` keeps the write tools out of the model's context. Without `developer` there is no shell and no file write tool; without `Extension Manager` the model cannot add an extension at runtime; without `summon`/`analyze` it cannot read local agents or files. `GOOSE_MODE: auto` is acceptable because no enabled tool can write.

### D-C OS sandbox for every run that touches mail
Every goose process that loads the profile at runtime is started by `mvp/bin/mvp-goose.sh`, which execs `srt --settings mvp/srt/srt-settings.json goose ...`. Allowed hosts: `api.deepseek.com`, `api.telegram.org`, `gmailmcp.googleapis.com`, `calendarmcp.googleapis.com`, `oauth2.googleapis.com`, `accounts.google.com`, `www.googleapis.com`. Writes: the profile root only (`TMPDIR` is set to its `tmp/` inside the sandbox only, because `srt` keeps its own bridge sockets in the outer `TMPDIR`). Reads denied: `~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.config/gcloud`, `~/.config/goose`, `~/.local/share/goose`, `~/code`, `~/Documents`, `~/Desktop`, `~/Downloads`. `~/Library/Keychains` stays readable because file-based keychains are opened in-process. Since `~/code` is denied, setup copies the goose binary into `~/.goose-mvp/bin/` (atomic rename) and `mvp-launchd.sh install` copies `mvp/` into `~/.goose-mvp/app/`; this also keeps the assistant working while the architect's clone is on another branch. A model fooled by a mail can at most write a bad summary.

### D-D Google login once, outside the sandbox, with nothing for the model to do
The OAuth flow needs a browser (`open`) and a loopback listener, both blocked by `srt`. `mvp-login-google.sh` runs `goose session` outside `srt` with the MVP profile and a fixed callback port (`GOOSE_OAUTH_CALLBACK_PORT=8765`); loading the extensions triggers the two consents; the architect then types `/exit` without sending a prompt, so no mail is read outside the sandbox. Tokens go to goose's secret store; refreshes later happen inside `srt` against `oauth2.googleapis.com`.

### D-E Secrets: keychain, typed by the architect, passed as env
`mvp-setup.sh` asks with `read -s` for the DeepSeek key, the Google client id and secret and the Telegram bot token, and stores them with `security add-generic-password -U -s asistente-mvp`. The launcher reads them and exports `DEEPSEEK_API_KEY`, `GOOGLE_MCP_CLIENT_ID`, `GOOGLE_MCP_CLIENT_SECRET` only for the goose process. The profile has no shell tool, so the model cannot print its environment.

### D-F Scheduling with launchd, not `goose schedule`
`goose schedule` needs a running goose server. launchd `StartCalendarInterval` runs `mvp-resumen.sh <recipe>`: it runs the recipe inside `srt` (`goose run --recipe ... --no-session -q`), then, outside the sandbox, posts stdout to the architect's chat with the Bot API (`sendMessage`, split at 3,900 characters, token passed through `curl --config -` so it never appears in `ps`). The destination chat id is fixed at setup; the model cannot choose it.

### D-G Telegram gateway
LaunchAgent `KeepAlive` runs `mvp-gateway.sh` → `mvp-goose.sh gateway start telegram --bot-token ...`. Setup writes `gateway_configs: [{gateway_type: telegram, max_sessions: 0, allowed_user_ids: [<id>]}]`, so only the architect can pair; the id comes from `getUpdates` after he sends `/start` to his bot, and he confirms it. `GOOSE_GATEWAY_MAX_TURNS=8`.

### D-H Budget
Hard stop = prepaid balance at DeepSeek. Soft stops = `max_turns` in each recipe (15), `GOOSE_MAX_TURNS=20`, `GOOSE_GATEWAY_MAX_TURNS=8`. `BudgetOperation` (F1.3) stays in the plan.

## Open questions (architect decides; recommended option first)

- **Q1 Google OAuth client type.** (a) Desktop app client (Google allows any loopback port for installed apps; nothing to register) *(recommended)*; (b) Web application client with redirect `http://127.0.0.1:8765/oauth_callback` (what the guide pre-selects for Claude/Antigravity).
- **Q2 goose binary.** (a) The fork's release build, by default the copy installed by `goose-platform` (D-50) in `~/.local/share/goose-platform/goose`; keeps the audit inspector with redacted arguments (D-48) *(recommended)*; (b) the upstream release binary (faster to get, no audit log).
- **Q3 Where tokens live if the keychain fails inside `srt`.** (a) Keep the keychain and allow the extra Mach service the violation log names *(recommended)*; (b) `GOOSE_DISABLE_KEYRING=1` with `~/.goose-mvp/config/secrets.yaml` (mode 600, readable by the sandboxed process).

## Risks / Trade-offs

- [Telegram gateway is experimental upstream] → it is optional for the morning summary (push path does not depend on it); friction-log records failures.
- [OAuth refresh or Google MCP elicitation fails inside `srt`] → day-2 check; fallback is to widen only the named host or Mach service, never to drop `srt`.
- [rustls/TLS needs `trustd.agent` on macOS] → if TLS fails inside `srt`, set `enableWeakerNetworkIsolation: true` (documented exfiltration vector through trustd; accepted only with the architect's OK). D-50 accepted this risk for `goose-platform` in cloud mode, not for the MVP; the MVP stays at `false` until he decides.
- [Prompt injection in mail alters the summary] → accepted; recipes tell the model mail is data and to flag suspicious mail; the manual injection test measures it.
- [Mac asleep at 07:00] → launchd runs the job at wake; VM later.
- [`srt` is a "beta research preview"] → pinned version; sandbox check before each upgrade.

## Migration Plan

Additive. Uninstall: `mvp/bin/mvp-launchd.sh uninstall`, delete `~/.goose-mvp`, delete the `asistente-mvp` keychain items, revoke the Google grant at myaccount.google.com/permissions and the bot in @BotFather.
