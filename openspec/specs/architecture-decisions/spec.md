# architecture-decisions Specification

## Purpose

Record the fork's architecturally significant decisions as ADRs in `docs/adr/`, with a minimum content and a supersede-not-rewrite rule, so a new reader can learn why the platform is built the way it is.

## Requirements

### Requirement: Decisions are recorded in docs/adr
The fork SHALL keep its Architecture Decision Records in `docs/adr/`, one Markdown file per decision named `NNNN-short-title.md` with a four-digit number that is never reused, plus a `README.md` that indexes every ADR with its title and status.

#### Scenario: Index lists every ADR
- **WHEN** `docs/adr/` contains files `0001-*.md`, `0002-*.md` and `0003-*.md`
- **THEN** `docs/adr/README.md` has one row per file with its number, title and status

### Requirement: Minimum content of an ADR
Each ADR SHALL contain a status (Proposed, Accepted, Deprecated or Superseded by ADR-NNNN), a date, and the sections Context, Decision, Alternatives considered, Consequences and Sources, and SHALL cite at least one canonical source by URL.

#### Scenario: ADR without a source is rejected
- **WHEN** an ADR has no URL under its Sources section
- **THEN** the change that adds it does not pass review

### Requirement: Accepted ADRs are superseded, not rewritten
A change to an accepted decision SHALL be recorded as a new ADR, and the earlier ADR's status SHALL become "Superseded by ADR-NNNN"; its other content SHALL stay unchanged.

#### Scenario: Superseding a decision
- **WHEN** a new ADR-0004 replaces the decision in ADR-0002
- **THEN** ADR-0002's status reads "Superseded by ADR-0004" and its other sections are unchanged
