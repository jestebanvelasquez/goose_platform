#!/usr/bin/env bash
# Corre una receta del MVP dentro del sandbox y te manda el resultado por
# Telegram. Lo llama launchd (07:00 diario y domingo 18:00); también a mano:
#
#   mvp/bin/mvp-resumen.sh resumen-matutino
#   mvp/bin/mvp-resumen.sh prepara-mi-semana
#
# El envío a Telegram ocurre aquí, fuera del sandbox, siempre a tu chat: el
# modelo no elige el destino.
set -euo pipefail

# shellcheck source=mvp/bin/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

recipe="${1:-}"
[[ "$recipe" =~ ^[a-z0-9-]+$ ]] || die "uso: $0 <receta>  (resumen-matutino | prepara-mi-semana)"
recipe_file="$MVP_DIR/recetas/${recipe}.yaml"
[[ -f "$recipe_file" ]] || die "no existe la receta $recipe_file"

mkdir -p "$MVP_LOGS"
stamp="$(date +%Y%m%d-%H%M%S)"
out="$MVP_LOGS/${recipe}-${stamp}.out"
err="$MVP_LOGS/${recipe}-${stamp}.err"

# La receta se copia dentro del perfil: el sandbox no deja leer ~/code.
cp "$recipe_file" "$MVP_ROOT/tmp/${recipe}.yaml"

status=0
"$MVP_DIR/bin/mvp-goose.sh" run --recipe "$MVP_ROOT/tmp/${recipe}.yaml" --no-session -q \
  >"$out" 2>"$err" || status=$?

if [[ "$status" -eq 0 && -s "$out" ]]; then
  telegram_send "$(cat "$out")"
else
  telegram_send "No pude preparar «${recipe}» (código ${status}). Registro: ${err}"
  exit 1
fi

# Se guardan los últimos 60 registros de cada receta.
find "$MVP_LOGS" -name "${recipe}-*" -type f | sort -r | tail -n +121 | while read -r old; do
  rm -f -- "$old"
done
