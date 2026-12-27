#!/usr/bin/env bash
# Gateway de Telegram del MVP, dentro del sandbox. Lo levanta launchd
# (mvp-launchd.sh install); también se puede correr a mano para probar.
set -euo pipefail

# shellcheck source=mvp/bin/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

token="$(secret_get TELEGRAM_BOT_TOKEN)"
[[ -n "$token" ]] || die "falta TELEGRAM_BOT_TOKEN: corre mvp/bin/mvp-setup.sh"
exec "$MVP_DIR/bin/mvp-goose.sh" gateway start telegram --bot-token "$token"
