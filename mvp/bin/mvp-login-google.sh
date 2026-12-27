#!/usr/bin/env bash
# Autoriza Gmail y Calendar una sola vez (y cuando Google pida volver a entrar).
#
# Corre FUERA del sandbox porque el inicio de sesión necesita abrir el
# navegador y recibir la respuesta en 127.0.0.1, dos cosas que srt bloquea.
# No se envía ningún mensaje al modelo, así que no se lee correo fuera del
# sandbox: goose solo carga las dos extensiones, eso dispara los permisos de
# Google, y sales con /exit.
set -euo pipefail

# shellcheck source=mvp/bin/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

require_installed
export_goose_env
export_goose_secrets

cat >&2 <<MSG
Se abrirá el navegador dos veces (Gmail y Calendar). En cada una:
  - entra con tu cuenta de Google y acepta los permisos de SOLO LECTURA;
  - si Google avisa de que la app no está verificada, es la tuya: "Continuar".
Cuando goose muestre el prompt, escribe /exit y Enter. No le escribas nada más.
Puerto de retorno: 127.0.0.1:${MVP_OAUTH_CALLBACK_PORT}
MSG
cd "$MVP_ROOT"
exec "$MVP_GOOSE" session
