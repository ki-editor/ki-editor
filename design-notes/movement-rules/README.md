# Core movement rules

**Status:** Idea, revision 1. Not discussed with the other maintainers. Not implemented.

## Idea in one paragraph

The four core movement pairs are meant to mean the same thing in every mode. Where they don't, Ki has added mode-specific movement code: Line's empty lines on `u` `o`, Char's first non-whitespace char, Global Quickfix. In iter-based modes, `u` `o` simply duplicate `j` `l`. The May 2026 keymap thread moved towards assigning keys by frequency. This topic takes the other route: **derive, don't override**.

- Each mode supplies facts: which units are meaningful or insignificant, its parent unit, and its default scope.
- Shared rules turn those facts into movements.
- Proposals are checked against explicit properties, such as reachability and no duplicate pairs, and frequency only breaks ties.

The missing general role is **outer movement** (move to the next parent unit). It derives Line's empty lines, matches Global Quickfix's file jumps, and is where [scope](../scope/README.md) plugs in.

## Documents

| File | Purpose |
|---|---|
| [proposal.md](./proposal.md) | Criterion, properties P1–P7, movement roles, candidate rules R1–R3, what scope contributes, examples |
| [current-behavior.md](./current-behavior.md) | Line mode today, the history (#1570, #1578, blog, Zulip), facts a rule must respect |
| [user-notes.md](./user-notes.md) | Owner's framing, from this discussion and the keymap thread |

Related: [movement matrix](../reference/movement-matrix.md), [keymap thread](../sources/zulip/re-evaluating-keymap-philosophy.md), [gap thread](../sources/zulip/gap-selection-mode.md), [scope exploration](../scope/exploration-units.md), [verb-target](../verb-target/README.md).

## Decision log

| # | Decision | Status |
|---|---|---|
| M1 | Modes supply data; movement behaviour is shared code | Proposed |
| M2 | A movement is accepted when one shared rule derives it | Proposed |
| M3 | Proposals are checked against P1–P7; frequency breaks ties | Proposed |
| M4 | Outer movement is a movement role | Proposed |
| M5 | Fine/Coarse stays where units split into meaningful and insignificant | Proposed |
| M6 | R2: where `u` `o` would duplicate another pair, they carry outer movement | Proposed |

## Open questions

| # | Question | Recommendation |
|---|---|---|
| MA | R2, R1 or R3? | R2; prototype R1 for comparison |
| MB | Keys for outer movement where `u` `o` aren't duplicates | Later |
| MC | Char `u` `o` | Try R2's result; revisit if the first non-whitespace char is missed |
| MD | Parent unit for iter-based modes with no scope | None until dynamic scopes exist |
| ME | Line's parent: paragraph or indentation block | Paragraph |
| MF | Is "duplicate pair" placement a rule or an exception? | Owner decides |
| MG | Syntax Node `^` `v` versus the direction property | Keep |
