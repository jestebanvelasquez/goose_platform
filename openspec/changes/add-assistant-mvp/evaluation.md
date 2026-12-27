# Evaluation (container checks, 2026-12-27)

Environment: Linux container, fork `platform` at `eb0e090` + this change, `goose` 1.64.0 debug build of the fork, `srt` 0.0.84 (bubblewrap + socat), fake `HOME`, secrets from test env vars (`MVP_SECRETS_BACKEND=env`), fake Telegram Bot API on `127.0.0.1:8901`. The container's own proxy does not allow `api.telegram.org` or `api.deepseek.com`, so those two hosts could not be reached past `srt` here.

| Check | Result |
|---|---|
| `shellcheck -x` on `mvp/bin/*.sh`, `mvp/bin/lib.sh`, `mvp/pruebas/*.sh` | clean |
| `bash -n` on every script | clean |
| `goose recipe validate` on both recipes | valid |
| `openspec validate add-assistant-mvp` | valid |
| `mvp-setup.sh` end to end (fake HOME): binary copied, Telegram id from `getUpdates`, config and policy rendered, files mode 600, folder 700 | OK |
| Profile loaded by goose (`goose info -v`): only `gmail` and `calendar` enabled; platform extensions keep `enabled: false` after goose's config migration | OK |
| Tools sent to the model with `available_tools` (from `llm_request` log) | `calendar__get_event`, `calendar__list_calendars`, `calendar__list_events`, `calendar__search_events`, `calendar__suggest_time`, `gmail__get_message`, `gmail__get_thread`, `gmail__list_labels`, `gmail__search_threads`, `load_skill` |
| Same, without `available_tools` (first run) | 40 tools, including `gmail__send_message`, `gmail__forward`, `gmail__trash_thread`, `calendar__create_event`, `calendar__delete_event` → `available_tools` added |
| `verificar-sandbox.sh`: example.com, `canary-mvp.invalid`, github.com | blocked |
| `verificar-sandbox.sh`: gmailmcp, calendarmcp, oauth2 (googleapis) | allowed |
| `verificar-sandbox.sh`: api.telegram.org, api.deepseek.com | passed `srt`, refused by the container's proxy (not a sandbox failure) |
| `verificar-sandbox.sh`: write outside the profile / inside `tmp/` | blocked / allowed |
| `verificar-sandbox.sh`: `~/.ssh`, `~/code` contents | not visible |
| `verificar-sandbox.sh`: goose starts inside `srt` | OK |
| `mvp-goose.sh run` inside `srt`: session starts, extensions load through the sandbox proxy | OK (model call refused by the container proxy) |
| `mvp-resumen.sh` with a stub goose printing ~11,000 characters | 4 messages (3,798 / 3,820 / 3,794 / 1,115 chars), all to chat `424242`, token only in the URL |
| `mvp-resumen.sh` with a stub goose exiting 7 | one failure notice with the log path; exit 1 |
| Telegram token visible to the goose process in the recipe run | no (`TELEGRAM_BOT_TOKEN` unset inside) |
| launchd templates rendered and parsed (`plistlib`) | OK: 07:00 daily, Sunday (0) 18:00, gateway KeepAlive |

Found and fixed during the checks:
- `TMPDIR` exported before `srt` broke its bridge sockets (`Failed to create bridge sockets`): now set only inside the sandbox.
- `~/Library/Keychains` removed from `denyRead` (file-based keychains are opened in-process).
- Read checks: Linux masks a denied folder as empty instead of failing `ls`; the check now asserts "no files visible", which holds on both systems.

Not checkable here (day 2 on the Mac): seatbelt behaviour, keychain inside `srt`, Google login and token refresh, the Telegram gateway, a real summary.

## Review after F0 closed (2026-12-27)

`platform` at `31dac63` merged into the branch; compared with D-47 to D-51 and `08-cierre-f0.md`.

| Finding | Change |
|---|---|
| `mvp-setup.sh` defaulted to `goose` from `PATH`, which on the architect's Mac is an old build without the audit | defaults to the `goose-platform` copy; fails if it is missing instead of falling back to `PATH` |
| The audit now stores redacted arguments (D-48), so mail and calendar queries reach `audit.jsonl` | documented in `LEEME.md` |
| Friction-log location and review date changed (D-51) | updated in `LEEME.md` |
| `trustd` accepted for `goose-platform` in cloud mode only (D-50) | enabled for the MVP too, with the architect's OK (2026-12-27); not yet tested on macOS |
