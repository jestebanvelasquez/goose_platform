#!/usr/bin/env bash
# Corre goose con el perfil del MVP, SIEMPRE dentro del sandbox srt.
# Todo lo demás (gateway, resúmenes, pruebas a mano) pasa por aquí.
#
#   mvp/bin/mvp-goose.sh run --text "¿qué tengo mañana?" --no-session
set -euo pipefail

# shellcheck source=mvp/bin/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

require_installed
export_goose_env
export_goose_secrets
cd "$MVP_ROOT"
# TMPDIR se cambia solo dentro del sandbox: srt usa el TMPDIR de fuera para sus
# propios sockets.
exec srt --settings "$MVP_SRT_SETTINGS" -- env "TMPDIR=$MVP_ROOT/tmp" "$MVP_GOOSE" "$@"
