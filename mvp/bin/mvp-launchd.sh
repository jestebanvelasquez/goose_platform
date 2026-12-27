#!/usr/bin/env bash
# Instala o quita los servicios de launchd del MVP.
#
#   mvp/bin/mvp-launchd.sh install     copia mvp/ a ~/.goose-mvp/app y carga los 3 servicios
#   mvp/bin/mvp-launchd.sh uninstall   los descarga y borra sus plist
#   mvp/bin/mvp-launchd.sh status      muestra si están cargados
#
# Los servicios usan una copia de mvp/ dentro del perfil, así cambiar de rama
# en tu clon de goose-platform no rompe el asistente. Para actualizarlo, vuelve
# a correr install desde la rama asistente_mvp.
set -euo pipefail

# shellcheck source=mvp/bin/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib.sh"

agents_dir="$HOME/Library/LaunchAgents"
domain="gui/$(id -u)"
services=(gateway resumen-matutino prepara-mi-semana)

label() { printf 'com.asistente.mvp.%s' "$1"; }

unload_all() {
  local s
  for s in "${services[@]}"; do
    launchctl bootout "$domain/$(label "$s")" 2>/dev/null || true
  done
}

case "${1:-}" in
  install)
    require_installed
    app="$MVP_ROOT/app"
    if [[ "$MVP_DIR" != "$app" ]]; then
      rm -rf "$app.new"
      mkdir -p "$app.new"
      cp -R "$MVP_DIR/." "$app.new/"
      rm -rf "$app"
      mv "$app.new" "$app"
    fi
    mkdir -p "$agents_dir" "$MVP_LOGS"
    unload_all
    for s in "${services[@]}"; do
      plist="$agents_dir/$(label "$s").plist"
      sed -e "s#__MVP_DIR__#${app}#g" -e "s#__MVP_ROOT__#${MVP_ROOT}#g" -e "s#__PATH__#${PATH}#g" \
        "$app/launchd/${s}.plist.tmpl" >"$plist"
      plutil -lint "$plist" >/dev/null
      launchctl bootstrap "$domain" "$plist"
      info "cargado $(label "$s")"
    done
    info "Registros en $MVP_LOGS"
    ;;
  uninstall)
    unload_all
    for s in "${services[@]}"; do
      rm -f "$agents_dir/$(label "$s").plist"
    done
    info "servicios quitados"
    ;;
  status)
    for s in "${services[@]}"; do
      if launchctl print "$domain/$(label "$s")" >/dev/null 2>&1; then
        info "$(label "$s"): cargado"
      else
        info "$(label "$s"): no cargado"
      fi
    done
    ;;
  *)
    sed -n '2,10p' "$0"
    exit 2
    ;;
esac
