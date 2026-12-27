# Tasks

Work split off to be done later.

## Record the reasons for design decisions on main

Split off on 2026-12-05 (owner: "커밋 메시지 ADR 정리 작업 분리해").

The code on main shows what each unit does, but not why its design was chosen.
The reasons now sit outside main:

- Claude's working notes (`docs/decisions/` on the `claude-notes` branch), written by Claude for its own use; the owner has not confirmed them.
- The session transcripts.

Ways to keep them on main, none chosen:

- Owner-confirmed decision records (ADRs) on main, for decisions that other units depend on or that chose between alternatives.
  A record can be amended when the decision changes.
- The reasons for a unit's choices in that unit's commit message.
  They stay with the code they explain, but a decision that spans units is split across commits.
- Both: ADRs for decisions that span units, and short reasons in commit messages for choices local to one unit.

Once a way is chosen, the existing unit commits (`Add internal key format`, `Add skiplist`, `Add batch writes and snapshot reads`, `Add kv layer with key locks`) need their reasons filled in.
