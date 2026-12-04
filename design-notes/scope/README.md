# Selection scope

**Status:** Proposal drafted. Multi-cursor behavior decided; keys and indicator deferred. Not implemented.

## Idea in one paragraph

A *scope* is a captured set of ranges that bounds navigation and actions. First/Last, search and Reveal operate on the units of the active selection mode *inside* the scope. Motivation: first/last line of a selection as an alternative to Swap Cursor/Swap Anchor, plus scoped search and scoped actions.

## Documents

| File | Purpose |
|---|---|
| [proposal.md](./proposal.md) | The proposed design, semantics, edge cases, worked examples |
| [current-behavior.md](./current-behavior.md) | Verified description of today's behavior |
| [user-notes.md](./user-notes.md) | Owner's framing and quotes, plus the First/Last matrix |

## Decision log

| # | Decision | Status |
|---|---|---|
| D1 | Scope is persistent state captured from the current selections, stored separately from them | Proposed |
| D2 | With no captured scope, each mode keeps its current implicit container (backward compatible) | Proposed |
| D3 | Only units fully inside a scope count | Proposed |
| D4 | Edit tracking follows range-shift rules; a fully covered range is dropped; no ranges left means implicit scope | Proposed |
| D5 | Multi-cursor movement stays all-or-nothing (one cursor with no destination blocks all) | **Decided** |

## Open questions

| # | Question | Recommendation |
|---|---|---|
| B | Persistent scope or one-shot modifier? | Persistent. One-shot cannot support scoped search or actions. |
| C | Does the scope stay fixed or follow the selection? | Fixed, with a single re-capture key. |
| E | Key bindings for capture/clear/pop | Deferred by owner. Depends on the keymap work in [sources/zulip](../sources/zulip/README.md). |
| F | Visual indicator for an active scope | Deferred by owner. Required before shipping. |
| G | How does scope relate to global search include/exclude globs? | Out of scope for v1. Keep `path` in the data type so it can be revisited. |
