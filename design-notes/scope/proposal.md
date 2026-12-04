# Selection scope: proposal

Status: draft. Multi-cursor movement is decided as all-or-nothing (D5). See [README](./README.md) for the decision log and open questions.

## 1. Model

```
Scope       = Vec<ScopeRange>      // empty = implicit scope
ScopeRange  = { path, range }      // path kept for future multi-file scopes
```

- **Capture** copies the ranges of the current selections, whatever produced them.
- The scope is stored **separately** from the selection set. Selections move inside it; it does not move with them.
- Scope and selection mode are independent axes: the mode defines the *unit*, the scope defines the *container*.

> **Invariant.** First/Last means the first/last unit of the active selection mode inside the selection's *effective scope*.

**Effective scope** (one rule, used everywhere below): for each selection, the effective scope is the captured range that contains the selection's cursor. If no captured range contains it, or nothing is captured, it is the mode's implicit container (§2).

## 2. Implicit scope (backward compatibility)

Today First/Last is mode-specific (see [current behavior](./current-behavior.md)): Character → line, Subword → word, Word → line, Line/Paragraph → file, Syntax Node → sibling context.

If the universal invariant used "file" as the default scope, Word First/Last would silently change. Instead:

- **No captured scope:** each mode supplies its own default container. Behavior is unchanged.
- **Captured scope:** the scope replaces that container.

The existing behavior then becomes "the mode's default scope", not a special case. No existing keybinding changes meaning.

### 2a. First/Last matrix

Scope (container) and selection mode (unit) are two axes. Each cell is the same function, "first/last unit inside container", not a separate command.

| Scope | Character | Subword | Word | Line | Paragraph | Syntax Node | Search/Result |
|---|---|---|---|---|---|---|---|
| File | First/last character of file | First/last subword of file | First/last word of file | First/last line of file | First/last paragraph of file | First/last top-level node | First/last match in file |
| Current line | First/last character of line | First/last subword of line | First/last word of line | The current line | N/A | First/last node on line | First/last match on line |
| Current word | First/last character of word | First/last subword of word | The current word | N/A | N/A | First/last node in word | First/last match in word |
| Paragraph | First/last character of paragraph | First/last subword of paragraph | First/last word of paragraph | First/last line of paragraph | The current paragraph | First/last node in paragraph | First/last match in paragraph |
| Syntax node | First/last character of node | First/last subword of node | First/last word of node | First/last line of node | First/last paragraph of node | First/last child/sibling in node | First/last match in node |
| Captured range | First/last character in range | First/last subword in range | First/last word in range | First/last line in range | First/last paragraph in range | First/last node in range | First/last match in range |
| Multiple captures | Each selection uses its own effective scope | ← | ← | ← | ← | ← | ← |

"N/A" means no unit fits fully inside the container, so there is no destination (§3, *Scope smaller than unit*). Syntax Node mode answers "first/last syntax node" in the active scope. It is not redefined as "first/last line"; that is Line mode's job.

### 2b. Relation to Swap Cursor and the "Last in X" menu

Two existing or proposed mechanisms overlap with scope. Persistence has to justify its extra keys against them.

**Swap Cursor (exists).** Select the container, Swap Cursor, switch mode: you land on the unit at the container's end. This is the documented use ([Other Movements](../../docs/docs/normal-mode/other-movements.md): "select a line and wish to change its last word").

**"Last in X" menu (Zulip proposal, [Last in X](../sources/zulip/feature-last-in-x.md)).** Stay in the unit mode, press Last-menu, then press the container mode: "last `<current mode>` in `<chosen mode>`". It is one-shot and has no state.

Key count for **one trip** to the last line of a `fn` node, starting with the node selected:

| Mechanism | Keys | Count |
|---|---|---|
| Swap Cursor | Swap Cursor, Line | 2 |
| Last in X | Line, Last-menu, Syntax Node | 3 |
| Scope | Capture, Line, Last | 3 |

For a single trip, scope is **not** cheaper. It pays off when the container is reused:

| Task inside the same container | Swap Cursor | Last in X | Scope |
|---|---|---|---|
| Last line, then first line, then last again | Re-select the container each time | 3 keys each time | 1 key each (`Last`/`First`) |
| `Next` that stops at the container's edge | Not possible | Not possible | Yes |
| Search only inside the container | Not possible | Not possible | Yes |
| Reveal only units inside the container | Not possible | Not possible | Yes |
| Container is an arbitrary extended or multi-cursor selection | Works for First/Last only | No: container must be a mode | Yes |

**They compose instead of competing.** "Last in X" is First/Last evaluated with a *temporary* effective scope, "the X containing the cursor". A captured scope is the same function with a *stored* effective scope. Both call one "unit inside container" function. So:

- v1 builds the persistent scope, because only persistence enables scoped search, Reveal and actions.
- "Last in X" can be added later as a thin one-shot front end to the same function, if keys allow, without any new semantics.
- Swap Cursor stays as it is.

## 3. Semantics

| Topic | Rule | Example |
|---|---|---|
| Straddling units | Only units fully inside the effective scope count | Scope = lines 3–5. Word mode First/Last never selects a word that starts on line 2. |
| Scope smaller than unit | No unit fits, so there is no destination, so no movement (all-or-nothing) | Scope = half a line, Line mode `Last`: nothing moves. |
| Edge of scope | Next/Previous/Up/Down have no destination past the edge, like a file edge | Cursor on the last word in scope, `Next` does nothing. |
| Multiple scopes | Each selection uses its effective scope. Movement stays all-or-nothing (D5) | 3 cursors, 3 scopes; if one has no destination, none move. |
| Selection spanning two ranges | Effective scope is the range containing its **cursor** | Selection covers ranges A and B, cursor in B: it navigates in B. |
| Selection outside every range | Effective scope is the mode's implicit container (§2), the same rule as "nothing captured" | Cursor placed by Go to Definition outside the scope navigates as today. |
| Adding cursors | MultiCursor adds a cursor *by a movement*, and movements are scoped, so new cursors stay inside the scope with no extra rule | In MultiCursor mode, `Next` past the scope edge adds nothing. |
| Syntax Node Parent/expand | The parent is bigger than the scope, so it is not fully inside and there is no destination | Scope = a statement; expanding to the enclosing block does nothing. |
| Syntax Node siblings | First/Last/Next consider only siblings fully inside the scope | Scope covers 3 of 5 arguments: First/Last pick among those 3. |
| Search | Matches are restricted to scope ranges | `n d foo` finds only matches inside the scope. |
| Reveal | Reveals only units inside the scope | Reveal Selection in Word mode shows only words in scope. |
| Actions | Actions that act on a mode's units (e.g. replace-all-in-search) apply to units inside the scope only | |
| Nesting | Capturing while a scope is active narrows it: each new range is intersected with the old ranges, and empty results are dropped. If nothing is left, the capture is refused and the old scope stays. `pop` restores the previous scope | Function body → one statement → pop → function body. |

The "outside every range" row is what keeps the system total: there is no state in which a selection has no scope, so D5 never blocks movement only because a cursor wandered out.

## 4. Edit tracking

Scope ranges reuse the existing range update ([`apply_edit`](../../src/char_index_range.rs)), with these rules:

| Edit | Result | Existing `apply_edit` |
|---|---|---|
| Entirely before the range | Range shifts | Same |
| Entirely after the range | Unchanged | Same |
| Strictly inside the range | Range end moves by the edit's delta | Same |
| Replacement that touches an edge but lies inside the range | Treated as inside: the range end moves by the delta | Same |
| Pure insertion exactly at either boundary | Does not grow the range (start boundary: shifts; end boundary: unchanged) | Same |
| Overlaps the back of the range | Clipped to the part before the edit | Same |
| Overlaps the front of the range | Clipped to the part after the edit, **shifted by the delta** | **Differs:** returns `edited.end..range.end` without the shift. This looks like an existing bug (range `10..20`, delete `5..15` gives `15..20`, should be `5..10`), but the test `trim_front_if_edited_range_intersects_front` asserts it. Ask the maintainers whether it is intended; if not, fix it in `apply_edit`, not in scope code. |
| Covers the whole range | That range is dropped | Same (`None`) |
| All ranges dropped | Scope reverts to implicit (**not** an empty file scope) | n/a |

The "all ranges dropped" row answers "what if I delete everything in a file scope": there is no stored file scope, so there is nothing to invalidate.

Multi-selection edits already produce a combined edit transaction; each scope range applies every edit in it.

**Known gap of the boundary rule** (open question H): with a line-captured scope, *Open above* on the scope's first line inserts at the start boundary, so the new line falls outside the scope. Appending inside the last line works, because a full-line range ends after the newline. Keeping the existing rule is predictable and needs no new code; revisit after use.

## 5. Worked examples

Ordered by where scope pays off, not by the original motivation (see §2b for why one-trip cases don't favor scope).

**Repeated First/Last in a block**

```
fn main() {        // 1
    let a = 1;     // 2
    let b = 2;     // 3
}                  // 4
```
1. Select the `fn` node (Syntax Node mode). Capture scope. Scope = lines 1–4.
2. Line mode, `Last`: line 4. `First`: line 1. `Next`: line 2.
3. Word mode, `Last`: `}`. Still inside the same scope; no re-selection needed.

**Scoped search**
1. Select lines 10–20, capture scope.
2. `n d` `foo`. Only matches in 10–20 are selectable; `Next` stops at the last one.
3. Replace all affects only those matches.

**Multi-cursor scopes**
1. Select three functions with multi-cursor, capture. Three scopes.
2. Word mode, `First`. Each cursor moves to the first word in its own function.
3. `Next` repeatedly: when any cursor reaches its function's last word, the whole set stops (D5).

**Cursor leaves the scope**
1. Scope = function `a`. Go to Definition jumps to function `b`, outside the scope.
2. Line mode `Last`: last line of the file (implicit scope), as today.
3. Jump back into `a`: `Last` is the last line of `a` again.

**Delete inside scope**
1. Scope = lines 3–5. Delete line 4. Scope = lines 3–4 (shrinks).
2. Delete lines 3–4. Range covered, dropped; scope reverts to implicit.

## 6. Interactions with other Ki concepts

| Concept | Interaction | Obvious? |
|---|---|---|
| Selection modes | Define the unit; scope bounds them | Yes |
| Movements | First/Last use the scope; Next/Previous stop at the edge | Yes for First/Last. Jump and Index: proposal is both restricted to in-scope units |
| Local search | Restricted to scope | Yes |
| Global search | Scope does not apply in v1; relation to include/exclude globs is open (G) | **No** |
| Reveal | Restricted to scope units | Yes |
| Extend (`v`) | Extension can't leave the scope | Proposal; confirm |
| Multi-cursor | One effective scope per cursor; adding cursors is a scoped movement (§3) | Yes |
| Swap Cursor / "Last in X" | Swap Cursor unchanged. "Last in X" = First/Last with a temporary scope (§2b) | Yes, given §2b |
| Non-movement jumps (Go to Definition, marks, pickers) | Not scoped; they can leave the scope, and then the implicit scope applies (§3) | **No**: confirm that these should not be scoped |
| Quickfix | Natural future source for multi-file scopes | **No**, deferred |
| File Explorer / prompts / pickers | Not affected: each is its own editor-like component with its own (empty) scope | Yes |
| Buffer switch | Scope is per buffer | Proposal; confirm |

## 7. Risks

- **Invisible state.** A scope with no visual indicator will feel like a bug. An indicator is a shipping requirement.
- **Stale scope after large refactors.** Mitigation: drop on full cover (§4), and provide a one-key clear.
- **Key budget.** Capture/clear/pop need keys; this competes with the keymap discussions in [sources/zulip](../sources/zulip/README.md). §2b shows scope only wins on reuse, so capture must be cheap (one key) to be worth it.
- **Existing `apply_edit` front-overlap bug** (§4). Scope ranges will hit it more often than selections do, because they live longer.

## 8. Suggested implementation order

1. Resolve the `apply_edit` front-overlap case (§4) with the maintainers; if it is a bug, fix it in a separate PR.
2. Data type + capture/clear + edit tracking (unit tests from §4).
3. Effective-scope lookup + First/Last in Line mode (the motivating case).
4. Generalize to the other modes via the matrix in §2a.
5. Scoped local search and Reveal.
6. Visual indicator.
7. Nesting/pop; "Last in X" front end; multi-file scopes only if wanted.
