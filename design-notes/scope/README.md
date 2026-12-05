# Selection scope

**Status:** Proposal revision 2 drafted. Multi-cursor behavior decided; keys and indicator deferred. A broader exploration (Local and Global as selection modes) has been added alongside it. Not implemented.

## Idea in one paragraph

A *scope* is the explicit domain of an operation. The selection mode says what a unit is; the scope says which units count. Ki already picks a domain silently for each feature: First/Last's per-mode container, Jump's viewport, Local vs Global. Scope lets the user set it. Motivation: first/last line of a selection as an alternative to Swap Cursor/Swap Anchor, plus scoped search and scoped actions. Scope pays off when a container is reused (repeated navigation, search, Reveal); for a single trip, Swap Cursor is as cheap or cheaper ([proposal §10](./proposal.md#10-alternatives-and-how-they-relate)).

## Documents

| File | Purpose |
|---|---|
| [proposal.md](./proposal.md) | Revision 2: domains, two tiers, storage on marks, the fence, edit tracking, worked examples |
| [exploration-units.md](./exploration-units.md) | Exploration: one ladder of units where Local = File and Global = Workspace, dynamic vs frozen scopes, File/Directory as modes |
| [cases.md](./cases.md) | Ledger of cases for and against scope |
| [current-behavior.md](./current-behavior.md) | Verified description of today's behavior |
| [user-notes.md](./user-notes.md) | Owner's framing and quotes |

Related: [selection modes and scopes inventory](../reference/selection-modes-and-scopes.md), [layers as verbs over targets](../verb-target/README.md), [core movement rules](../movement-rules/README.md).

## Decision log

From [proposal §13](./proposal.md#13-decision-log-changes-and-open-questions).

| # | Decision | Status |
|---|---|---|
| D1 | Scope is a range set used as a fence, stored with the range-mark type and updated on the marks path, separate from the mark set | Proposed |
| D2 | With no scope, each feature keeps its default domain | Proposed |
| D3 | Only units fully inside the effective domain count | Proposed |
| D4 | Edit tracking follows `apply_edit` with the front-overlap fix; equal-range replacement keeps the range (pending K); all ranges dropped dissolves the scope, announced | Proposed |
| D5 | Multi-cursor movement stays all-or-nothing | **Decided** |
| D6 | Effective domain is the scope range containing the cursor; outside every range, the default domain applies and the editor shows the selection is outside the scope | Proposed |
| D7 | Capture replaces the scope. Narrow intersects (refuses empty). Add/Exclude are union/difference. Pop restores the previous scope | Proposed |
| D8 | Two independent tiers: local (ranges in a buffer) and global (files) | Proposed. Challenged by the exploration (U3) |
| D9 | Local scope sources are the current selections. Global sources are file marks, quickfix files and the current file | Proposed |
| D10 | Select scope makes the scope ranges the selections | Proposed |
| D11 | With a scope, First/Last replaces the default container instead of intersecting with it | Proposed |
| D12 | Mode switch is not scoped. Extend's moving end is scoped. Split is unchanged | Proposed |

## Open questions

Proposal questions, from [proposal §13](./proposal.md#13-decision-log-changes-and-open-questions):

| # | Question | Recommendation |
|---|---|---|
| B | Persistent scope, "Last in X", or both? | Both. Persistent scope first; "Last in X" later as a front end |
| C | Fixed scope or follow the selection? | Fixed. Resolved by D7 and D10 |
| E | Key bindings | Deferred by owner. Capture and Dissolve must each be one key |
| F | Visual indicator | Deferred by owner. Required in v1, including "outside scope" |
| G | Relation to include/exclude globs | Resolved by D8: global scope first, then globs |
| H | Should an insertion at a scope boundary grow the range? | No for v1. Revisit after use |
| I | Should Go to Definition, marks and pickers be scoped? | No. Resolved by D6 |
| J | Soft fence or hard fence? | Soft fence |
| K | Should a replacement exactly equal to a range keep the range? | Yes. Ask the maintainers |
| L | Should the scope be the live mark set? | No |
| M | Should undo restore dropped scope ranges? | No for v1 |
| N | Should global scope entries carry ranges? | Files only in v1 |
| O | Should scope persist across sessions? | No |
| P | Syntax Node First/Last when the current node is the captured node | No destination for v1 |
| Q | Capture File Explorer folders into the global scope? | Later |

Exploration questions, from [exploration-units.md §8](./exploration-units.md#8-open-questions):

| # | Question | Recommendation |
|---|---|---|
| U1 | Adopt the unit ladder as the model behind revision 2? | Yes, as the conceptual model; ship the frozen local scope first |
| U2 | Dynamic (unit-typed) scopes in v1? | After v1 |
| U3 | Keep D8's independent tiers, or let a Workspace scope fence local movement? | Owner decides. Keep D8 for v1 |
| U4 | File order in Workspace and file-set scopes | Tree order; file sets keep their own order |
| U5 | File as a selection mode | Yes, as the first experiment |
| U6–U10 | Directory mode, Viewport mode, cost of workspace-wide "All", scope keys, multibuffer selection sets | Later; see the exploration |
| U11 | Which keys carry outer movement and Directory parent/child, given the keymap thread's decision that `i` `k` stay vertical | Owner decides; two options in the exploration |
