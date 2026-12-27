# Tasks

Scope: touch only `mvp/**` and this change folder. No Rust, TypeScript, `Cargo.*`, `.github/` or `ui/`. Never commit secrets. Factory route: docs/config (no Rust gate); one Kimi pass.

## 1. Profile, sandbox and recipes

- [x] 1.1 `mvp/perfil/config.yaml.tmpl`: provider, model placeholder, `GOOSE_MODE: auto`, turn limits, telemetry off, `gmail`/`calendar` `streamable_http` with pre-registered client and read-only scopes, every platform extension `enabled: false`, Telegram allowlist placeholder. Verify: parses as YAML; only `gmail` and `calendar` enabled.
- [x] 1.2 `mvp/srt/srt-settings.json.tmpl`: allowlist of 7 hosts (port 443), writes only in the profile root, reads of credential and code folders denied. Verify: parses as JSON.
- [x] 1.3 `mvp/recetas/resumen-matutino.yaml` and `prepara-mi-semana.yaml` with the untrusted-mail rules. Verify: `goose recipe validate` passes on both.

## 2. Scripts and services

- [x] 2.1 `mvp/bin/lib.sh` (paths, keychain, env, Telegram send with token via `curl --config -`, message split at 3,900).
- [x] 2.2 `mvp-setup.sh` (checks, binary copy with atomic rename, secrets via `security ... -w` prompt, Telegram id from `getUpdates` confirmed by the architect, render config once, render sandbox policy).
- [x] 2.3 `mvp-goose.sh` (always `srt --settings ... -- goose`), `mvp-login-google.sh` (outside `srt`, fixed callback port, no prompt), `mvp-gateway.sh`, `mvp-pair.sh`, `mvp-resumen.sh` (recipe in `srt`, send outside, failure notice, log rotation).
- [x] 2.4 `mvp-launchd.sh` and `mvp/launchd/*.plist.tmpl` (gateway KeepAlive; 07:00 daily; Sunday 18:00), using a copy of `mvp/` in `~/.goose-mvp/app`. Verify: `plutil -lint` (macOS) / `plistlib` parse.
- [x] 2.5 `mvp/pruebas/verificar-sandbox.sh` and `prueba-inyeccion-correo.md`.
- [x] 2.6 `mvp/LEEME.md` (Spanish): day-1 steps for the architect, install, daily use, what it does not protect, uninstall.

## 3. Checks in the container (Linux)

- [x] 3.1 `shellcheck` and `bash -n` clean on every script.
- [x] 3.2 Rendered profile loads in the fork's `goose` (debug build): extensions listed as expected, recipes validate.
- [x] 3.3 `srt` on Linux with the rendered policy: blocked host, blocked write, allowed write (see `evaluation.md`).
- [x] 3.4 `mvp-resumen.sh` end to end against a fake Telegram API and a stub goose: message split and failure notice.

## 4. On the architect's Mac (day 2)

- [ ] 4.1 `verificar-sandbox.sh` all OK on macOS (seatbelt).
- [ ] 4.2 Google login with a Desktop client and fixed port; token refresh works inside `srt` (keychain reachable).
- [ ] 4.3 First `resumen-matutino` delivered to Telegram; gateway answers a question after pairing.
- [ ] 4.4 Injection test recorded in the friction-log.
- [ ] 4.5 Kimi pass on this change (docs route).
