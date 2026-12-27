# shellcheck shell=bash
# Funciones comunes de los scripts del asistente MVP. Se carga con `source`.
# Variables usadas por los scripts que cargan este archivo.
# shellcheck disable=SC2034

MVP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MVP_ROOT="${MVP_ROOT:-$HOME/.goose-mvp}"
MVP_KEYCHAIN_SERVICE="${MVP_KEYCHAIN_SERVICE:-asistente-mvp}"
MVP_GOOSE="$MVP_ROOT/bin/goose"
MVP_SRT_SETTINGS="$MVP_ROOT/srt-settings.json"
MVP_LOGS="$MVP_ROOT/logs"
MVP_OAUTH_CALLBACK_PORT="${MVP_OAUTH_CALLBACK_PORT:-8765}"

# Nombres de los secretos en el llavero (cuenta dentro del servicio asistente-mvp).
MVP_SECRET_NAMES=(DEEPSEEK_API_KEY GOOGLE_MCP_CLIENT_ID GOOGLE_MCP_CLIENT_SECRET TELEGRAM_BOT_TOKEN)

die() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

info() {
  printf '%s\n' "$*" >&2
}

# MVP_SECRETS_BACKEND=env solo existe para las pruebas en Linux: lee los
# secretos de variables MVP_TEST_<NOMBRE>. En la Mac siempre es el llavero.
secret_get() {
  local name="$1"
  if [[ "${MVP_SECRETS_BACKEND:-keychain}" == "env" ]]; then
    local var="MVP_TEST_${name}"
    printf '%s' "${!var:-}"
    return 0
  fi
  security find-generic-password -s "$MVP_KEYCHAIN_SERVICE" -a "$name" -w 2>/dev/null || true
}

# Pide el valor con el propio comando `security` (no pasa por argumentos ni
# por este script), así no queda en el historial ni en `ps`.
secret_prompt() {
  local name="$1"
  info ""
  info "Escribe ${name} (no se ve mientras escribes; te lo pide dos veces):"
  security add-generic-password -U -s "$MVP_KEYCHAIN_SERVICE" -a "$name" -w \
    || die "no se pudo guardar ${name} en el llavero"
}

# Exporta los secretos que necesita el proceso de goose. El token de Telegram
# no se exporta: solo lo usan mvp-gateway.sh y telegram_send.
export_goose_secrets() {
  local name value
  for name in DEEPSEEK_API_KEY GOOGLE_MCP_CLIENT_ID GOOGLE_MCP_CLIENT_SECRET; do
    value="$(secret_get "$name")"
    [[ -n "$value" ]] || die "falta ${name}: corre mvp/bin/mvp-setup.sh"
    export "${name}=${value}"
  done
}

# Variables comunes de cada proceso de goose del MVP.
export_goose_env() {
  export GOOSE_PATH_ROOT="$MVP_ROOT"
  export GOOSE_TELEMETRY_OFF=1
  export GOOSE_OAUTH_CALLBACK_PORT="$MVP_OAUTH_CALLBACK_PORT"
}

require_installed() {
  [[ -x "$MVP_GOOSE" ]] || die "no está $MVP_GOOSE: corre mvp/bin/mvp-setup.sh"
  [[ -f "$MVP_SRT_SETTINGS" ]] || die "no está $MVP_SRT_SETTINGS: corre mvp/bin/mvp-setup.sh"
  command -v srt >/dev/null 2>&1 || die "no está srt: npm install -g @anthropic-ai/sandbox-runtime@0.0.84"
}

telegram_chat_id() {
  local f="$MVP_ROOT/telegram-chat-id"
  [[ -s "$f" ]] || die "no está $f: corre mvp/bin/mvp-setup.sh"
  tr -d '[:space:]' <"$f"
}

# Llama a la Bot API sin poner el token en la línea de comandos: curl lee la
# URL desde su configuración por stdin. Los demás argumentos van a curl.
telegram_api() {
  local method="$1"
  shift
  local token
  token="$(secret_get TELEGRAM_BOT_TOKEN)"
  [[ -n "$token" ]] || die "falta TELEGRAM_BOT_TOKEN: corre mvp/bin/mvp-setup.sh"
  printf 'url = "%s/bot%s/%s"\n' "${MVP_TELEGRAM_API_BASE:-https://api.telegram.org}" "$token" "$method" \
    | curl -sS --max-time 30 --config - "$@"
}

# Envía un texto al chat del usuario, partido en trozos que Telegram acepta
# (límite 4096; se corta en 3900 en el último salto de línea posible).
telegram_send() {
  local text="$1" chat_id chunk max=3900 cut
  chat_id="$(telegram_chat_id)"
  while [[ -n "$text" ]]; do
    if ((${#text} <= max)); then
      chunk="$text"
      text=""
    else
      chunk="${text:0:max}"
      cut="${chunk%$'\n'*}"
      if [[ "$cut" != "$chunk" && ${#cut} -gt 1000 ]]; then
        chunk="$cut"
      fi
      text="${text:${#chunk}}"
      text="${text#$'\n'}"
    fi
    telegram_api sendMessage --data-urlencode "chat_id=${chat_id}" \
      --data-urlencode "text=${chunk}" -o /dev/null \
      || info "no se pudo enviar un mensaje a Telegram"
  done
}
