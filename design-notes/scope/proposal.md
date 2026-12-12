# Selection scope: proposal

Status: draft, revision 2. Multi-cursor movement is decided as all-or-nothing (D5). §13 lists the changes this revision makes to the decision log in the [README](./README.md).

**What changed from revision 1.** Scope is reframed as the *explicit domain* that Ki's operations already have implicitly (§1–2). Storage reuses the mark machinery instead of a new type (§3). Leaving a scope is never silent (§5). Capture now replaces the scope, and narrowing is a separate operation (§4). Local and global scopes are separate tiers that mirror `n` / `space` (§3). Multi-cursor split is treated as the parallel counterpart of scope, not a competitor (§10).

## 1. The idea

Every Ki operation that walks over units already has a **domain**: the region whose units it considers. Ki chooses that domain silently and differently for each feature (§2). Scope makes the domain an explicit parameter that the user sets.

- The **selection mode** defines the *unit*.
- The **scope** defines the *domain*.
- With no scope set, each feature keeps the domain it has today, called its **default domain**.

> **Invariant.** An operation that navigates or enumerates units considers only units fully inside the selection's *effective domain* (§3).

What scope adds that nothing in Ki has today is a **fence**: one cursor moving through units with the guarantee that scoped movements cannot take it out. Multi-cursor split already covers the parallel case, acting on every unit at once (§10).

**Why build it.** Scope is justified by generalisation, not by saving keys on a single trip (§10):

- **One parameter.** It replaces the per-feature domains of §2 with one parameter and one rule: units of the mode, inside the domain. The per-mode First/Last containers, Jump's viewport, and Local vs Global become default values of that parameter.
- **The container movements need.** The [movement rules](../movement-rules/proposal.md#6-what-scope-contributes) topic derives per-mode movements, such as Line's empty lines and Global Quickfix's file jumps, from one outer-movement role. That role needs a parent unit, and the scope is where it comes from.
- **Both sides recorded.** Cases for and against are kept in the [ledger](./cases.md). None of the cases for depends on saving keys on one trip.

## 2. Domains Ki already has

These are facts about current behavior. See [current behavior](./current-behavior.md) for details.

| Feature | Default domain today | Where |
|---|---|---|
| First/Last | Depends on the mode: line (Character, Word), word (Subword), file (Line, Full Line, Paragraph), siblings (Syntax Node) | The default implementation hardcodes the file as `CharIndex(0)` and `buffer.len_chars()` in [`selection_mode/mod.rs`](../../src/selection_mode/mod.rs). [`word.rs`](../../src/selection_mode/word.rs) and [`character.rs`](../../src/selection_mode/character.rs) override it with the line |
| Next/Previous, Up/Down | File | Movement stops at the buffer edges |
| Jump | Visible lines | `jumps()` takes `line_number_ranges` in [`selection_mode/mod.rs`](../../src/selection_mode/mod.rs) |
| Reveal Selection | The mode's selections in the file | [Space Menu: Reveal](../../docs/docs/normal-mode/space-menu.md) |
| Local secondary modes (`n`) | Current buffer | [Secondary Selection Modes](../../docs/docs/normal-mode/selection-modes/secondary.md) |
| Global secondary modes (`space`) | Project, filtered by include/exclude globs | [Search in Ki](../../docs/docs/normal-mode/search-config.md) |
| Multi-cursor split | Each current selection; only units fully inside it | `set_selection_mode` in [`editor/mod.rs`](../../src/components/editor/mod.rs) uses `is_supserset_of` |
| Global Multicursor, Global Reveal | The quickfix list | [Global Reveal and Multi-cursor](../../docs/docs/global-reveal-and-multicursor.md) |
| Select All, Index | File | [Actions](../../docs/docs/normal-mode/actions.md), [Core Movements](../../docs/docs/normal-mode/core-movements.md) |

Two consequences:

- The "fully inside" rule (D3) is not new. Split already uses it.
- The First/Last container is already a parameter in the code, held as a constant. Scope replaces the constant with the effective domain.

## 3. Model

### Two tiers

Ki already separates local (`n`) from global (`space`) operations. Scope follows the same split.

| Tier | Contents | Read by | Default when unset |
|---|---|---|---|
| **Local scope** | Ranges in one buffer | Local operations: core movements, Jump, Index, Select All, Reveal, local secondary modes | Each feature's default domain (§2) |
| **Global scope** | A set of files (v1). The type can hold ranges per file later | Global secondary modes, global search, Global Reveal, Global Multicursor | The project, filtered by globs |

The tiers are independent. Scoping to a function never restricts a global search, and scoping global search to some files never fences navigation inside a buffer.

### Storage: reuse marks

Ki already stores range sets that span files and update after edits:

- **Range marks**: `HashMap<AbsolutePath, Vec<CharIndexRange>>` in [`context.rs`](../../src/context.rs), updated after every edit in `Context::handle_applied_edits` with `CharIndexRange::apply_edit`.
- **File marks**: an ordered set of paths, kept correct across renames by `rename_path_mark`.
- **Quickfix list**: ranges across files, also updated in `handle_applied_edits`.

The local scope uses the range-mark type and the same update path, as a separate set next to the marks. The global scope uses the file-mark type. **Nothing about storage or edit tracking is new**. Only the role is new: using a set as a fence.

Scope is a separate set, not the mark set itself, so bookmarks and the fence don't change each other (open question L).

### Effective domain

For each selection and each operation:

| Situation | Effective domain |
|---|---|
| Local operation, no local scope | The feature's default domain (§2). Unchanged behavior |
| Local operation, cursor inside a local scope range | That range |
| Local operation, scope set but cursor outside every range | The default domain, **and the editor shows that the selection is outside the scope** (§5) |
| Global operation | The global scope if set, else the project. Include/exclude globs still apply on top |

The cursor is the selection's cursor end (`CharIndexRange::as_char_index`). Containment is end-exclusive, so a cursor at the boundary of two adjacent ranges belongs to the range that starts there.

**With a scope set, First/Last replaces the default container. It does not intersect with it.** Word `Last` means the last word in the scope, not the last word of the line. That replacement is the point: First/Last follows the domain you set, not a default you had to memorize.

## 4. Operations

| Operation | Effect | Notes |
|---|---|---|
| **Capture** | Replace the local scope with the current selections' ranges | Works with any selection: extended, multi-cursor, or produced by a secondary mode |
| **Capture global** | Replace the global scope with a set of files | Sources: file marks (File Explorer can open and mark several files), the files in the quickfix list, the current file |
| **Select scope** | Make the scope ranges the current selections | The inverse of Capture. Use it to get back into the scope, or to turn the fence into cursors (then split) |
| **Narrow** | Intersect each scope range with the current selections | An empty result is refused and the scope is unchanged |
| **Add / Exclude** | Union / difference with the current selections | The same verbs as Keep Match / Remove Match for cursors. Exclude covers what exclude globs do today |
| **Dissolve** | Clear the scope | Announced |
| **Pop** | Restore the scope before the last Capture/Narrow/Add/Exclude | |

**Sources compose through selections.** Anything Ki can turn into selections can become a local scope, with no rule per source:

- Git hunks: cursors at all hunks, then Capture. Gives "only my changes".
- Search matches, diagnostics: the same way.
- Range marks: select them, then Capture.
- The enclosing function or class: select it (Parent, or a future "select enclosing symbol" from LSP document symbols), then Capture. That future command is a selection feature, not a scope feature.

## 5. The fence: leaving is never silent

The guarantee is **"scoped movements never leave the scope, and anything that leaves says so."**

| Case | Behavior |
|---|---|
| A scoped movement has no destination inside the scope | Nothing moves (all-or-nothing, D5), and the editor reports that the selection is at the edge of the scope. This feedback must differ from reaching a file edge |
| Something unscoped lands outside the scope (Go to Definition/References, Movement History, undo/redo restoring a selection, pickers, quickfix jumps, mouse) | The jump succeeds. The editor shows that the selection is outside the scope. Scoped movements use the default domain until the cursor re-enters the scope or the user runs Select scope |
| An edit drops the last scope range (§7) | The scope dissolves, and the editor says so |

A hard fence that refuses jumps leaving the scope, like Emacs narrowing, is the alternative. It's open question J; the recommendation is the soft fence above, because Go to Definition out of a class is a legitimate need.

A visual indicator is therefore part of what scope means, not polish. Ki already asks the user to track one ambient axis, the selection mode, and shows it. Scope adds a second axis, the domain, and needs the same visibility. The indicator's design is deferred (open question F), but it ships in v1.

## 6. How each operation composes

### Free: domain substitution at two points in the code

| Point | Operations that get scope from it |
|---|---|
| Unit enumeration (`all_selections` / `selections_in_line_number_ranges`) | Jump (scope ∩ visible lines), Reveal, local secondary modes (search, diagnostics, git hunks, marks), Select All, Index |
| The First/Last default implementation (the hardcoded `0` / `len_chars`) and the Word/Character line overrides | First/Last in position-based modes |

### Free: one containment check

For every other movement, compute the result as today, then reject it as "no destination" if it isn't fully inside the effective domain. Units are ordered, so if the next unit sticks out past the edge, every later unit does too. This covers:

- Next/Previous and Up/Down in all modes.
- Syntax Node Parent/expand: the parent is larger than the scope, so it's rejected.
- MultiCursor "add cursor by movement": new cursors stay inside the scope.
- Extend: the moving end is a movement, so it is checked. The anchor may stay outside if the extension started outside.

### Needs a specific rule

| Operation | Rule | Reason |
|---|---|---|
| Syntax Node First/Last | Siblings of the current node, restricted to those fully inside the scope | First/Last is tree-based, not a position search. Known oddity: if the current node *is* the captured node, its siblings are outside, so First/Last has no destination (open question P) |
| Mode switch (`Movement::Current`) | Not scoped. It selects the unit under the cursor even if that unit sticks out | A scoped mode switch could fail and leave the user stuck in the old mode. Later movements are scoped |
| Multi-cursor split | Unchanged: each selection is its own domain | Split is already scoped by the selections being split |
| Typing and edits | Not fenced | Scope bounds navigation, not where you may edit |
| Global search | Files in the global scope, then globs | Two filters, applied in that order |

## 7. Edit tracking

Scope ranges go through the same update path as marks (`Context::handle_applied_edits` → `CharIndexRange::apply_edit` in [`char_index_range.rs`](../../src/char_index_range.rs)). That has known consequences, and scopes hit them more often than marks because users navigate inside them.

| Case | Current `apply_edit` result | Proposal |
|---|---|---|
| Edit before / after / strictly inside the range | Shift / unchanged / resize | Keep |
| Pure insertion at either boundary | Doesn't grow the range | Keep for v1 (open question H) |
| Edit overlaps the front of the range | Returns `edit.end..range.end` **without the edit's offset** (range `10..20`, delete `5..15` → `15..20`, should be `5..10`). The test `trim_front_if_edited_range_intersects_front` asserts this | Looks like a bug. Fix it in `apply_edit` in a separate PR. That also fixes marks, quickfix and selections |
| Edit **exactly equal** to the range, with non-empty replacement text | `None`: range dropped | Keep the range as the replacement's range (open question K). Otherwise "capture, then change the captured text" destroys the scope |
| Edit covers more than the range, or deletes it | `None`: range dropped | Keep |
| All ranges dropped | n/a | The scope dissolves, announced (§5) |

**Format-on-save.** Saving applies the formatter's output as a line-based diff (`get_edit_transaction` in [`buffer.rs`](../../src/buffer.rs)). Without the fixes above:

- A scope inside one line is dropped whenever the formatter touches that line.
- A multi-line scope whose first line changes hits the front-overlap bug and ends up in the wrong place.

**Boundary gap.** A scope captured in Line mode (trimmed) ends before the trailing newline. Typing at the end of the scope's last line, or *Open above* on its first line, inserts at a boundary, so the new text falls outside the scope. Full Line captures don't have the end-of-line problem.

**Undo.** An undo that brings back text doesn't bring back a scope range that the original edit dropped (open question M).

## 8. Worked examples

**Search inside a class, one match at a time**

```python
class Cart:                       # 1
    def add(self, item):          # 2
        self.total += item.price  # 3
    def clear(self):              # 4
        self.total = 0            # 5
class Invoice:                    # 6
    def total(self): ...          # 7
```

1. Cursor in `add`. Select the `Cart` node (Syntax Node, Parent until the class). Capture. Scope = lines 1–5.
2. `n d` `total`. Next: line 3, then line 5. Next again: nothing moves, and the editor reports the edge of the scope. Line 7 is never reached.
3. Today the same search continues into `Invoice` on line 7, with nothing to signal that you left `Cart`.

**Errors in one function only**

1. Select the function, Capture.
2. Diagnostics mode, First/Next: only diagnostics inside the function. At the last one, Next reports the edge.

**First/Last follow the domain you set**

```
use std::io;              // 1
fn main() {               // 2
    let a = compute(x);   // 3
    log(a);               // 4
}                         // 5
```

| Cursor on `compute` | No scope | Scope = `fn main` (lines 2–5) |
|---|---|---|
| Word `Last` | Last word of line 3 (the default domain) | Last word of the function |
| Line `Last` | Last line of the file | Line 5 |
| Line `Index 2` (1-based) | Line 2 of the file | Line 3, the function's second line |

**Global search in some files**

1. In File Explorer, open and mark `cart.py` and `invoice.py`. Capture global from the file marks.
2. `space d` `total`: results only from those two files. Globs still apply.
3. Local navigation inside `cart.py` is not fenced: the tiers are independent.

**Narrowing like a pipeline**

1. `space d` `foo`: the quickfix list holds every file containing `foo`.
2. Capture global from the quickfix files.
3. `space d` `bar`: only files containing both `foo` and `bar`. This is Ki's version of `rg -l foo | xargs rg bar`.

**Fence and cursors, two views of one set**

1. Multi-cursor on three functions. Capture: three scope ranges.
2. Word `First`: each cursor moves to the first word of its own function.
3. Select scope, then MultiCursor and switch to Line mode: split gives one cursor per line of the three functions. That's the parallel view.

**Leaving the scope**

1. Scope = function `a`. Go to Definition jumps to `b`, outside the scope. The jump succeeds and the editor shows "outside scope".
2. Word `Last`: last word of the line (default domain), as today.
3. Select scope: back inside `a`, and scoped navigation resumes.

**An edit dissolves the scope**

1. Scope = lines 3–5. Delete line 4: scope = lines 3–4.
2. Delete lines 3–4: the range is covered and dropped. The scope dissolves, and the editor says so.

## 9. Backward compatibility

- **No scope set:** every operation keeps its current default domain. No key changes meaning.
- **Local scope set:** First/Last, Next/Previous, Jump, Index, Select All, Reveal and local secondary modes are restricted to the scope. First/Last *replaces* the per-mode default container (§3).
- **Global scope set:** only global operations are restricted.
- **Marks** are unaffected: scope is a separate set.
- **The `apply_edit` fixes in §7** change behavior for marks, quickfix entries and selections, and ship as separate PRs.

## 10. Alternatives and how they relate

| Mechanism | What it does | Relation to scope |
|---|---|---|
| Swap Cursor (exists) | One trip to the end of a container: select it, Swap Cursor, switch mode (2 keys) | Cheaper for a single trip. Scope wins on reuse, fencing and global use. Stays as is |
| Multi-cursor split (exists) | Turns each selection into one cursor per unit fully inside it | The **parallel** counterpart: act on all units at once. Scope is the **sequential** one: move through units one at a time inside a fence. Select scope + split converts between them (§8) |
| Per-mode default containers (exist, e.g. Word First/Last = line since #1735) | Fixed domain per mode | These become the default domains. Scope overrides them while set |
| "Last in X" ([Zulip](../sources/zulip/feature-last-in-x.md)) | One-shot: last current-mode unit in the chosen mode's unit | First/Last with a temporary domain, "the X containing the cursor". Can be added later as a front end to the same function |
| Configurable default containers | The user picks each mode's default domain in config | Gives expression without ambient state, but no fence, no scoped search, no global tier. Complementary |
| Emacs narrowing (prior art) | Hides text outside a region; every command respects it | A hard fence. This proposal is a soft fence with visible "outside" state (§5) |

Key count for **one trip** to the last line of a `fn` node, starting with the node selected:

| Mechanism | Keys | Count |
|---|---|---|
| Swap Cursor | Swap Cursor, Line | 2 |
| Last in X | Line, Last-menu, Syntax Node | 3 |
| Scope | Capture, Line, Last (+ Dissolve later) | 3–4 |

Scope doesn't justify itself by single trips. The cases that justify it are those Swap Cursor and split cannot do: fenced sequential navigation (§8, class search and diagnostics), First/Last in a domain the user chose, and the global tier. Jump, Index and Reveal improve once scope exists but aren't reasons to build it.

## 11. Risks

- **Ambient state.** Scope is a second axis the user must track while pressing keys. It needs the same visibility as the selection mode (§5).
- **Stale scope.** A forgotten scope turns movements into no-ops. This is mitigated by edge feedback, an announced dissolve, and the indicator.
- **Capture cost for containers defined by meaning.** "The function" or "the class" is several Parent presses away from inside it. A future "select enclosing symbol" would help.
- **Edit tracking.** Scope shares `apply_edit` with marks, so it inherits the front-overlap bug and the equal-range drop. Format-on-save triggers both regularly (§7).
- **Key budget.** Capture, Select scope, Dissolve, Capture global, and later Narrow/Add/Exclude/Pop. These compete with the keymap discussions in [sources/zulip](../sources/zulip/README.md). Capture and Dissolve must be cheap, because scope only wins on reuse.

## 12. Suggested implementation order

1. Fix the `apply_edit` front-overlap case, and decide on equal-range replacement (§7). Separate PRs that also affect marks and quickfix.
2. Local scope storage on the marks update path. Capture, Select scope, Dissolve. A minimal indicator, including "outside scope".
3. Domain substitution at the two points in §6: First/Last, Jump, Index, Select All, Reveal, local secondary modes.
4. The containment check for other movements, plus edge feedback.
5. Syntax Node, mode switch and Extend rules (§6).
6. Global scope: capture from file marks and quickfix; global search and global secondary modes.
7. Narrow / Add / Exclude / Pop. The "Last in X" front end. Global scope ranges if wanted.

## 13. Decision log changes and open questions

These update the tables in the [README](./README.md).

### Decisions

| # | Decision | Change |
|---|---|---|
| D1 | Scope is a range set used as a fence. It is stored with the range-mark type and updated on the marks path, separate from the mark set | Revised: reuses marks storage |
| D2 | With no scope, each feature keeps its default domain | Reframed: "implicit container" is now "default domain", per feature not only per mode |
| D3 | Only units fully inside the effective domain count | Unchanged. Split already uses this rule |
| D4 | Edit tracking follows `apply_edit`, with the front-overlap fix; an equal-range replacement keeps the range (pending K); all ranges dropped dissolves the scope, announced | Revised |
| D5 | Multi-cursor movement stays all-or-nothing | Unchanged (**Decided**) |
| D6 | Effective domain is the scope range containing the cursor; outside every range, the default domain applies **and the editor shows the selection is outside the scope** | Revised: never silent |
| D7 | Capture replaces the scope. Narrow intersects, and refuses an empty result. Add and Exclude are union and difference. Pop restores the previous scope | Revised: resolves the conflict between re-capture and intersection |
| D8 | Two independent tiers: local (ranges in a buffer, read by local operations) and global (files, read by global operations) | New |
| D9 | Local scope sources are the current selections. Every other source reaches scope by first becoming selections. Global sources are file marks, quickfix files and the current file | New |
| D10 | Select scope makes the scope ranges the selections (the inverse of Capture) | New |
| D11 | With a scope, First/Last replaces the default container instead of intersecting with it | New |
| D12 | Mode switch is not scoped. Extend's moving end is scoped. Split is unchanged | New |

### Open questions

| # | Question | Recommendation |
|---|---|---|
| B | Persistent scope, "Last in X", or both? | Both. Persistent scope first; "Last in X" later as a front end (§10). |
| C | Fixed scope or follow the selection? | Fixed. Resolved by D7 (Capture replaces) and D10 (Select scope). |
| E | Key bindings | Deferred by owner. Capture and Dissolve must each be one key. |
| F | Visual indicator | Design deferred by owner. Required in v1, including the "outside scope" state (§5). |
| G | Relation to include/exclude globs | Resolved by D8: global scope first, then globs. Exclude may later subsume exclude globs. |
| H | Should an insertion at a scope boundary grow the range? | No for v1. Known gaps: Line (trimmed) captures at the end of the last line, and *Open above* on the first line (§7). Revisit after use. |
| I | Should Go to Definition, marks and pickers be scoped? | No. Resolved by D6: they may leave, and leaving is shown. |
| J | Soft fence (jumps may leave, shown) or hard fence (jumps out are refused, like narrowing)? | Soft fence (§5). |
| K | Should a replacement exactly equal to a range keep the range? | Yes. Ask the maintainers, since marks would change too. |
| L | Should the scope be the live mark set instead of a separate set? | No. It would mix bookmarks with the fence. Marks stay a capture source (D9). |
| M | Should undo restore scope ranges dropped by the undone edit? | No for v1. |
| N | Should global scope entries carry ranges (e.g. git hunks across files)? | Files only in v1. The type allows ranges later. |
| O | Should scope persist across sessions like marks? | No. Scope lasts for the session. |
| P | Syntax Node First/Last when the current node *is* the captured node | No destination for v1 (its siblings are outside). Revisit if it feels broken. |
| Q | Should File Explorer folders be capturable into the global scope? | Later. File marks hold files only today, so folders need path marks to accept directories. |
