# Asistente MVP

Cada mañana a las 7:00 te llega por Telegram el resumen de tu correo y tu día, y
el domingo a las 18:00 el plan de la semana. Durante el día le preguntas por
Telegram ("¿qué tengo el jueves?", "¿me escribió X?").

**Solo lee.** No puede enviar correos, crear eventos, correr comandos ni sacar
datos a ningún sitio fuera de una lista corta de dominios. Diseño y decisiones:
`openspec/changes/add-assistant-mvp/`.

## Cómo está armado

| Pieza | Qué es |
|---|---|
| goose | Tu fork, con un perfil propio en `~/.goose-mvp` que no toca tu goose normal |
| Gmail y Calendar | Servidores MCP oficiales de Google, con permisos de solo lectura |
| Sandbox | `srt` de Anthropic: la red solo sale a DeepSeek, Telegram y Google; solo escribe en `~/.goose-mvp` |
| Telegram | Gateway de goose (preguntas) + envío programado de los resúmenes a tu chat |
| Programación | launchd de macOS |
| Secretos | Llavero de macOS (servicio `asistente-mvp`). Los escribes tú; ningún agente los ve |

## Día 1: lo que haces tú (unos 30 minutos, en la Mac)

### 1. Google (cliente OAuth en "personal mode")

1. Abre la configuración rápida de Google Cloud en modo personal:
   https://console.cloud.google.com/auth/overview/personal?apis=ws,wsmcp&clientType=desktop&isAgent=true
   Crea un proyecto nuevo (p. ej. `asistente-mvp`). La página activa las APIs y los servicios MCP.
   Si prefieres hacerlo a mano, activa: `gmailmcp.googleapis.com`, `calendarmcp.googleapis.com`,
   `gmail.googleapis.com` y `calendar-json.googleapis.com`.
2. Pantalla de consentimiento: tipo **External**, y en **Audience > Test users** agrega tu propia cuenta de Gmail.
3. Permisos: agrega solo estos cuatro.
   - `https://www.googleapis.com/auth/gmail.readonly`
   - `https://www.googleapis.com/auth/calendar.calendarlist.readonly`
   - `https://www.googleapis.com/auth/calendar.events.readonly`
   - `https://www.googleapis.com/auth/calendar.events.freebusy`
4. Cliente OAuth de tipo **Desktop app** (aplicación de escritorio). Si aparece la casilla
   "Use this client for an AI-powered agent", márcala.
5. Deja a mano el **Client ID** y el **Client secret**. Los vas a pegar en el paso de instalación, nada más.

### 2. Telegram (bot)

1. En Telegram, abre **@BotFather**, manda `/newbot`, ponle nombre y un usuario que termine en `bot`.
2. Guarda el **token** que te da.
3. Manda `/setjoingroups` → elige tu bot → **Disable** (que nadie lo meta en grupos).
4. Abre tu bot y mándale `/start`.

### 3. Lo que tiene que estar instalado

- `srt`: `npm install -g @anthropic-ai/sandbox-runtime@0.0.84` (instálalo tú, fuera de cualquier sandbox).
- El goose de tu fork. Si ya instalaste `goose-platform` (D-50), no tienes que compilar nada: el instalador usa
  esa copia (`~/.local/share/goose-platform/goose`). Si no, compílalo con `cargo build --release -p goose-cli`
  e instala con `GOOSE_BIN=target/release/goose mvp/bin/mvp-setup.sh`. No uses el `goose` de tu
  PATH si es una instalación vieja: no tiene el audit.
- La clave de DeepSeek con saldo prepago (el saldo es el tope de gasto).

## Instalación (en Terminal)

Primero, una copia de esta rama en su propia carpeta. Así no cambias de rama en `goose-platform`, donde trabaja la fábrica:

```bash
cd ~/code/a2a/h-e-owner/goose-platform && git fetch origin asistente_mvp
git worktree add -b asistente_mvp ../asistente-mvp origin/asistente_mvp
cd ../asistente-mvp
```

Desde ahí:

```bash
mvp/bin/mvp-setup.sh                           # pide las 4 claves y tu id de Telegram
mvp/bin/mvp-login-google.sh                    # autoriza Gmail y Calendar; luego /exit
mvp/pruebas/verificar-sandbox.sh               # todo debe salir OK
mvp/bin/mvp-resumen.sh resumen-matutino        # prueba: te llega el resumen a Telegram
mvp/bin/mvp-launchd.sh install                 # gateway encendido + resúmenes programados
mvp/bin/mvp-pair.sh                            # código de emparejamiento: mándaselo a tu bot
```

Después, la prueba de inyección: `mvp/pruebas/prueba-inyeccion-correo.md`.

## Uso diario

- Pregúntale por Telegram. Cada pregunta tiene un tope de 8 pasos del modelo.
- Cada fricción, escribe "fricción: …" en el chat del proyecto y se anota en `docs/friction-log.md`. El uso del MVP
  cuenta para las dos semanas de uso diario que quedaron abiertas al cerrar F0; se revisan el 10 ene 2027 (D-51).
- Registros: `~/.goose-mvp/logs/`. Audit de cada herramienta que usa: `~/.goose-mvp/state/audit.jsonl`. Estado de los servicios: `mvp/bin/mvp-launchd.sh status`.

## Qué no protege (léelo)

- **Un correo malicioso puede ensuciar el resumen** (omitir algo, inventar urgencias). No puede sacar
  datos ni actuar, pero no te fíes a ciegas de un "no hay nada importante".
- **El audit guarda lo que el asistente busca** en tu correo y calendario (los argumentos de cada herramienta, no los
  correos). Las claves salen como `[REDACTED]` y los correos como `j***@dominio`, pero el resto del texto queda en
  tu Mac, en un archivo que solo lee tu usuario (D-48).
- **El token del bot** aparece en la lista de procesos de tu Mac mientras corre el gateway (goose
  solo lo acepta como argumento). Solo lo ve tu usuario.
- **`trustd` queda abierto**, el servicio de macOS que verifica certificados, porque goose no conecta sin él.
  `srt` avisa de que es una vía posible para sacar datos. Lo aceptaste el 27 dic: aquí el modelo no tiene shell
  ni herramientas de escritura con las que usarla.
- **La Mac tiene que estar despierta.** Si duerme a las 7:00, el resumen sale al despertar.
- **El gateway de Telegram es experimental** en goose. Si falla, los resúmenes programados siguen
  llegando (no dependen de él).
- **Google puede pedirte entrar de nuevo** (por ejemplo cada 7 días mientras la app esté en modo
  "Testing"). Se arregla con `mvp/bin/mvp-login-google.sh`.

## Actualizar o quitar

- Actualizar: `git pull` en `~/code/a2a/h-e-owner/asistente-mvp` y `mvp/bin/mvp-launchd.sh install` (copia `mvp/` a `~/.goose-mvp/app`).
- Cambiar una clave: `mvp/bin/mvp-setup.sh --rotate TELEGRAM_BOT_TOKEN` (o la que sea).
- Quitar: `mvp/bin/mvp-launchd.sh uninstall`, borrar `~/.goose-mvp`, borrar las entradas `asistente-mvp`
  del Llavero, revocar el acceso en https://myaccount.google.com/permissions y borrar el bot en @BotFather.
