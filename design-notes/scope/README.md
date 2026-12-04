# Selection scope

**Status:** Proposal drafted. Multi-cursor behavior decided; keys and indicator deferred. Not implemented.

## Idea in one paragraph

A *scope* is a captured set of ranges that bounds navigation and actions. First/Last, search and Reveal operate on the units of the active selection mode *inside* the scope. Motivation: first/last line of a selection as an alternative to Swap Cursor/Swap Anchor, plus scoped search and scoped actions. Scope pays off when a container is reused (repeated navigation, search, Reveal); for a single trip, Swap Cursor is as cheap or cheaper ([proposal §2b](./proposal.md#2b-relation-to-swap-cursor-and-the-last-in-x-menu)).

## Documents

| File | Purpose |
|---|---|
| [proposal.md](./proposal.md) | The proposed design: model, First/Last matrix, comparison with alternatives, semantics, edit tracking, worked examples |
| [current-behavior.md](./current-behavior.md) | Verified description of today's behavior |
| [user-notes.md](./user-notes.md) | Owner's framing and quotes |

## Decision log

| # | Decision | Status |
|---|---|---|
| D1 | Scope is persistent state captured from the current selections, stored separately from them | Proposed |
| D2 | With no captured scope, each mode keeps its current implicit container (backward compatible) | Proposed |
| D3 | Only units fully inside a scope count | Proposed |
| D4 | Edit tracking follows range-shift rules; a fully covered range is dropped; no ranges left means implicit scope | Proposed |
| D5 | Multi-cursor movement stays all-or-nothing (one cursor with no destination blocks all) | **Decided** |
| D6 | Each selection's effective scope is the captured range containing its cursor, else the mode's implicit container | Proposed |
| D7 | Nested capture intersects range by range; a capture that leaves nothing is refused | Proposed |

## Open questions

| # | Question | Recommendation |
|---|---|---|
| B | Persistent scope, one-shot "Last in X" menu, or both? | Both, layered: persistent scope in v1 (only it enables scoped search, Reveal, actions); "Last in X" later as a one-shot front end to the same function. See [§2b](./proposal.md#2b-relation-to-swap-cursor-and-the-last-in-x-menu). |
| C | Does the scope stay fixed or follow the selection? | Fixed, with a single re-capture key. |
| E | Key bindings for capture/clear/pop | Deferred by owner. Depends on the keymap work in [sources/zulip](../sources/zulip/README.md). Capture must be one key, since scope only wins on reuse. |
| F | Visual indicator for an active scope | Deferred by owner. Required before shipping. |
| G | How does scope relate to global search include/exclude globs? | Out of scope for v1. Keep `path` in the data type so it can be revisited. |
| H | Should an insertion at a scope boundary grow the range? | No for v1 (matches existing `apply_edit`). Known gap: *Open above* on the first line of the scope. Revisit after use. |
| I | Should Go to Definition, marks and pickers be scoped? | No. They are jumps, not unit movements; leaving the scope falls back to the implicit scope (D6). |
