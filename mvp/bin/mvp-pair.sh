#!/usr/bin/env bash
# Genera el código de emparejamiento de Telegram. Mándaselo a tu bot desde tu
# cuenta (la única permitida) mientras el gateway está encendido.
set -euo pipefail

exec "$(dirname "${BASH_SOURCE[0]}")/mvp-goose.sh" gateway pair telegram
