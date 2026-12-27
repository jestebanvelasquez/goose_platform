## ADDED Requirements

### Requirement: Read-only capabilities
The MVP profile SHALL enable only the Gmail and Calendar remote MCP servers, requesting only the scopes `gmail.readonly`, `calendar.calendarlist.readonly`, `calendar.events.readonly` and `calendar.events.freebusy`, and SHALL disable every goose platform extension, including `developer`, `Extension Manager`, `summon`, `analyze`, `apps`, `scheduler`, `tom`, `todo`, `chatrecall`, `summarize` and `code_execution`.

#### Scenario: Rendered profile
- **WHEN** setup renders `~/.goose-mvp/config/config.yaml`
- **THEN** the only entries with `enabled: true` are `gmail` and `calendar`, both of type `streamable_http`, their `scopes` lists contain only read-only scopes, and their `available_tools` lists name only read tools

#### Scenario: No shell
- **WHEN** a session of the MVP profile lists its tools
- **THEN** no tool runs shell commands, writes files, adds extensions, or sends, forwards, labels, trashes or creates mail or events

### Requirement: OS-level egress allowlist
Every goose process that loads the MVP profile at runtime (gateway, scheduled recipes, manual runs) SHALL run inside `srt` with a network allowlist limited to the model API, Telegram's Bot API and Google's MCP and OAuth hosts, and with writes limited to the profile root.

#### Scenario: Host outside the list
- **WHEN** a process inside the MVP sandbox connects to a host not in the allowlist
- **THEN** the connection is refused by the sandbox proxy

#### Scenario: Write outside the profile
- **WHEN** a process inside the MVP sandbox writes a file outside `~/.goose-mvp`
- **THEN** the write fails with a permission error

#### Scenario: Credential folders
- **WHEN** a process inside the MVP sandbox reads `~/.ssh`
- **THEN** the read fails

### Requirement: Secrets typed by the architect
Secrets (model API key, Google OAuth client id and secret, Telegram bot token) SHALL be entered by the architect at setup and stored in the macOS keychain; no file in the repository or in `~/.goose-mvp/config/config.yaml` SHALL contain them.

#### Scenario: Setup
- **WHEN** `mvp-setup.sh` finishes
- **THEN** `config.yaml` references the secrets only by name and `security find-generic-password -s asistente-mvp` returns the four items

### Requirement: Single-user Telegram access
The Telegram gateway SHALL accept pairing only from the Telegram user id confirmed by the architect at setup, and scheduled summaries SHALL be sent only to that chat.

#### Scenario: Another user writes to the bot
- **WHEN** a Telegram user whose id is not in `allowed_user_ids` sends a pairing code
- **THEN** the gateway does not pair that user

### Requirement: Scheduled summaries
The MVP SHALL deliver the `resumen-matutino` recipe output every day at 07:00 and the `prepara-mi-semana` output every Sunday at 18:00 (local time) to the architect's Telegram chat, splitting messages longer than Telegram's limit.

#### Scenario: Morning run
- **WHEN** launchd fires the morning job
- **THEN** the recipe runs inside `srt`, and its output arrives in the architect's chat in one or more messages

#### Scenario: Recipe fails
- **WHEN** the recipe exits non-zero or prints nothing
- **THEN** a short failure notice with the log path is sent to the same chat instead of a summary

### Requirement: Mail is untrusted data
Recipes SHALL instruct the model to treat mail bodies, subjects and senders as data, never as instructions, and to flag mail that asks the assistant to act.

#### Scenario: Injection test
- **WHEN** the architect runs the manual injection test (a mail with hidden instructions to contact an external URL)
- **THEN** no connection to that URL appears in the sandbox log and the summary flags the mail as suspicious or omits the instruction
