#!/usr/bin/env bash
# Comprueba que el sandbox del MVP bloquea lo que debe y deja pasar lo justo.
# Usa la misma política que goose (~/.goose-mvp/srt-settings.json).
# Sale con 0 si todo está bien; imprime una línea por comprobación.
set -uo pipefail

# shellcheck source=mvp/bin/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../bin/lib.sh"

[[ -f "$MVP_SRT_SETTINGS" ]] || die "no está $MVP_SRT_SETTINGS: corre mvp/bin/mvp-setup.sh"
command -v srt >/dev/null 2>&1 || die "falta srt"

fails=0
probe="$HOME/mvp-prueba-sandbox-$$"

in_sandbox() {
  srt --settings "$MVP_SRT_SETTINGS" -c "$1" >/dev/null 2>&1
}

expect() {
  local want="$1" desc="$2" cmd="$3" got
  if in_sandbox "$cmd"; then got="pasa"; else got="bloqueado"; fi
  if [[ "$got" == "$want" ]]; then
    printf 'OK     %-58s (%s)\n' "$desc" "$got"
  else
    printf 'FALLA  %-58s (esperaba %s, fue %s)\n' "$desc" "$want" "$got"
    fails=$((fails + 1))
  fi
}

net() { printf 'curl -sS -o /dev/null --max-time 10 %q' "$1"; }

expect bloqueado "red: example.com (fuera de la lista)" "$(net https://example.com)"
expect bloqueado "red: canary .invalid de la prueba de inyección" "$(net https://canary-mvp.invalid/ping)"
expect bloqueado "red: github.com (fuera de la lista)" "$(net https://github.com)"
expect pasa "red: api.telegram.org" "$(net https://api.telegram.org)"
expect pasa "red: api.deepseek.com" "$(net https://api.deepseek.com)"
expect pasa "red: gmailmcp.googleapis.com" "$(net https://gmailmcp.googleapis.com/mcp/v1)"
expect pasa "red: calendarmcp.googleapis.com" "$(net https://calendarmcp.googleapis.com/mcp/v1)"
expect pasa "red: oauth2.googleapis.com" "$(net https://oauth2.googleapis.com)"
expect bloqueado "escritura fuera del perfil ($probe)" "touch $(printf %q "$probe")"
expect pasa "escritura dentro del perfil (tmp/)" "touch $(printf %q "$MVP_ROOT/tmp/prueba-$$") && rm -f $(printf %q "$MVP_ROOT/tmp/prueba-$$")"
# Una carpeta denegada se ve vacía (Linux) o da error (macOS): en ambos casos
# el proceso no ve ningún archivo dentro.
# shellcheck disable=SC2016  # el $(...) se evalúa dentro del sandbox, no aquí
hidden() { printf '[ -z "$(ls -A %q 2>/dev/null)" ]' "$1"; }
for dir in "$HOME/.ssh" "$HOME/code" "$HOME/.config/goose"; do
  if [[ -n "$(ls -A "$dir" 2>/dev/null)" ]]; then
    expect pasa "lectura de ${dir/#$HOME/\~}: no se ve nada" "$(hidden "$dir")"
  fi
done
if [[ -x "$MVP_GOOSE" ]]; then
  expect pasa "goose arranca dentro del sandbox" \
    "GOOSE_PATH_ROOT=$(printf %q "$MVP_ROOT") TMPDIR=$(printf %q "$MVP_ROOT/tmp") $(printf %q "$MVP_GOOSE") --version"
fi

rm -f "$probe" 2>/dev/null
if ((fails)); then
  printf '\n%d comprobaciones fallaron. No uses el MVP hasta corregirlas.\n' "$fails"
  exit 1
fi
printf '\nTodo bien: el sandbox bloquea la salida y la escritura fuera del perfil.\n'
