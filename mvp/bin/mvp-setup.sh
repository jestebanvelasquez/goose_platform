#!/usr/bin/env bash
# Prepara el asistente MVP en esta Mac. Se puede correr las veces que haga
# falta: solo pide lo que falta.
#
#   mvp/bin/mvp-setup.sh                  primera vez, o para completar lo que falte
#   mvp/bin/mvp-setup.sh --rotate NOMBRE  cambiar un secreto (p. ej. TELEGRAM_BOT_TOKEN)
#   mvp/bin/mvp-setup.sh --force-config   regenerar config.yaml (guarda copia; se pierde el emparejamiento)
#
# Variables opcionales:
#   GOOSE_BIN    binario de goose a instalar (por defecto, el que instaló goose-platform)
#   GOOSE_MODEL  modelo de DeepSeek (por defecto deepseek-v4-pro)
#   MVP_ROOT     carpeta del perfil (por defecto ~/.goose-mvp)
set -euo pipefail

# shellcheck source=mvp/bin/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

rotate=""
force_config=0
while (($#)); do
  case "$1" in
    --rotate)
      rotate="${2:-}"
      [[ -n "$rotate" ]] || die "--rotate necesita un nombre: ${MVP_SECRET_NAMES[*]}"
      shift 2
      ;;
    --force-config)
      force_config=1
      shift
      ;;
    -h | --help)
      sed -n '2,14p' "$0"
      exit 0
      ;;
    *) die "opción desconocida: $1" ;;
  esac
done

if [[ -n "$rotate" && ! " ${MVP_SECRET_NAMES[*]} " =~ \ $rotate\  ]]; then
  die "no conozco el secreto $rotate (son: ${MVP_SECRET_NAMES[*]})"
fi

if [[ "$(uname -s)" != "Darwin" && "${MVP_ALLOW_NON_MACOS:-0}" != "1" ]]; then
  die "el MVP está pensado para macOS (llavero y launchd)"
fi
command -v curl >/dev/null 2>&1 || die "falta curl"
command -v srt >/dev/null 2>&1 \
  || die "falta srt. Instálalo tú, fuera de cualquier sandbox: npm install -g @anthropic-ai/sandbox-runtime@0.0.84"

goose_model="${GOOSE_MODEL:-deepseek-v4-pro}"

# 1. Carpetas del perfil (solo para tu usuario).
mkdir -p "$MVP_ROOT"/{bin,config,data,state,tmp,logs}
chmod 700 "$MVP_ROOT"

# 2. Copia propia del binario de goose. Queda dentro del perfil porque el
#    sandbox no deja leer ~/code, y así una compilación nueva no cambia el MVP
#    hasta que vuelvas a correr este script. Se reemplaza con mv (atómico).
#    No se busca `goose` en el PATH: puede ser una versión sin el audit.
src_bin="${GOOSE_BIN:-$HOME/.local/share/goose-platform/goose}"
[[ -f "$src_bin" && -x "$src_bin" ]] \
  || die "no encuentro el goose de tu fork en $src_bin. Indica cuál usar: GOOSE_BIN=/ruta/a/goose $0"
cp "$src_bin" "$MVP_GOOSE.new"
chmod 755 "$MVP_GOOSE.new"
mv -f "$MVP_GOOSE.new" "$MVP_GOOSE"
info "goose instalado desde $src_bin: $("$MVP_GOOSE" --version 2>/dev/null | head -1 || echo '?')"

# 3. Secretos en el llavero, escritos por ti.
for name in "${MVP_SECRET_NAMES[@]}"; do
  if [[ "$rotate" == "$name" || -z "$(secret_get "$name")" ]]; then
    secret_prompt "$name"
  fi
done

# 4. Tu id de Telegram: el único usuario que podrá hablar con el bot.
chat_file="$MVP_ROOT/telegram-chat-id"
if [[ ! -s "$chat_file" ]]; then
  info ""
  info "Abre tu bot en Telegram y mándale /start. Luego pulsa Enter aquí."
  read -r _
  updates="$(telegram_api getUpdates --get --data-urlencode 'allowed_updates=["message"]' || true)"
  candidates=""
  if command -v python3 >/dev/null 2>&1; then
    candidates="$(printf '%s' "$updates" | python3 -I -c '
import json, sys
try:
    data = json.load(sys.stdin)
except ValueError:
    sys.exit(0)
seen = set()
for update in data.get("result", []):
    chat = (update.get("message") or {}).get("chat") or {}
    if chat.get("type") == "private" and chat.get("id") not in seen:
        seen.add(chat.get("id"))
        print(chat.get("id"), "@" + str(chat.get("username", "")), chat.get("first_name", ""))
')"
  fi
  if [[ -n "$candidates" ]]; then
    info "El bot recibió mensajes de:"
    info "$candidates"
  else
    info "No veo mensajes nuevos en el bot (o falta python3)."
  fi
  read -r -p "Escribe tu id de Telegram (el número de la lista): " chat_id
  [[ "$chat_id" =~ ^[0-9]+$ ]] || die "el id debe ser un número"
  printf '%s\n' "$chat_id" >"$chat_file"
  chmod 600 "$chat_file"
fi
chat_id="$(telegram_chat_id)"

# 5. config.yaml del perfil (sin secretos). goose lo modifica al emparejar, así
#    que solo se genera si no existe o con --force-config.
config="$MVP_ROOT/config/config.yaml"
if [[ ! -f "$config" || "$force_config" == "1" ]]; then
  if [[ -f "$config" ]]; then
    cp "$config" "$config.$(date +%Y%m%d-%H%M%S).bak"
  fi
  sed -e "s/__GOOSE_MODEL__/${goose_model}/" \
    -e "s/__TELEGRAM_USER_ID__/${chat_id}/" \
    "$MVP_DIR/perfil/config.yaml.tmpl" >"$config"
  chmod 600 "$config"
  info "generado $config"
fi

# 6. Política del sandbox con la ruta real del perfil.
sed -e "s#__MVP_ROOT__#${MVP_ROOT}#g" "$MVP_DIR/srt/srt-settings.json.tmpl" >"$MVP_SRT_SETTINGS"
chmod 600 "$MVP_SRT_SETTINGS"

info ""
info "Listo. Sigue con:"
info "  1. mvp/bin/mvp-login-google.sh      (una vez: autorizar Gmail y Calendar en el navegador)"
info "  2. mvp/pruebas/verificar-sandbox.sh (comprueba que el sandbox bloquea lo que debe)"
info "  3. mvp/bin/mvp-resumen.sh resumen-matutino   (prueba manual: te llega a Telegram)"
info "  4. mvp/bin/mvp-launchd.sh install   (gateway siempre encendido y resúmenes programados)"
