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

> **Invariant.** First/Last means the first/last unit of the active selection mode inside the active scope.

## 2. Implicit scope (backward compatibility)

Today First/Last is mode-specific (see [current behavior](./current-behavior.md)): Character → line, Subword → word, Word → line, Line/Paragraph → file, Syntax Node → sibling context.

If the universal invariant used "file" as the default scope, Word First/Last would silently change. Instead:

- **No captured scope:** each mode supplies its own default container. Behavior is unchanged.
- **Captured scope:** the scope replaces that container.

The existing behavior then becomes "the mode's default scope", not a special case. No existing keybinding changes meaning.

## 3. Semantics

| Topic | Rule | Example |
|---|---|---|
| Straddling units | Only units fully inside the scope count | Scope = lines 3–5. Word mode First/Last never selects a word that starts on line 2. |
| Edge of scope | Next/Previous/Up/Down clamp, like a file edge (no valid destination, no movement) | Cursor on the last word in scope, `Next` does nothing. |
| Multiple scopes | Each selection is paired with the scope range containing it. Movement stays all-or-nothing | 3 cursors, 3 scopes; if one has no destination, none move. |
| Selection outside any scope | Not paired; the movement does not apply to it, so the set does not move (all-or-nothing) | Cursor added after capture, outside the ranges. |
| Search | Matches are restricted to scope ranges | `n d foo` finds only matches inside the scope. |
| Reveal | Reveals only units inside the scope | Reveal Selection in Word mode shows only words in scope. |
| Actions | Actions that act on a mode's units (e.g. replace-all-in-search) apply to units inside the scope only | |
| Nesting | Capturing while a scope is active narrows it to the intersection. A `pop` restores the previous scope | Function body → one statement → pop → function body. |

## 4. Edit tracking

Scope ranges are tracked the same way existing ranges are (see `CharIndexRange::apply_edit` in current behavior), with these rules:

| Edit | Result |
|---|---|
| Entirely before the range | Range shifts |
| Strictly inside the range | Range grows or shrinks by the edit's delta |
| Replacement that touches an edge but lies inside the range | Treated as inside: the range end moves by the delta |
| Pure insertion exactly at a boundary | Does not grow the range |
| Covers the whole range | That range is dropped |
| All ranges dropped | Scope reverts to implicit (**not** an empty file scope) |

The last row answers "what if I delete everything in a file scope": there is no stored file scope, so there is nothing to invalidate.

Multi-selection edits already produce a combined edit transaction; each scope range applies every edit in it.

## 5. Worked examples

**Last line of a syntax block** (the Swap Cursor motivation)

```
fn main() {        // 1
    let a = 1;     // 2
    let b = 2;     // 3
}                  // 4
```
1. Select the `fn` node (Syntax Node mode).
2. Capture scope. Scope = lines 1–4.
3. Switch to Line mode, `Last`. Selection is line 4.
4. `First`. Selection is line 1.

**Scoped search**
1. Select lines 10–20, capture scope.
2. `n d` `foo`. Only matches in 10–20 are selectable; `Next` stops at the last one.

**Multi-cursor scopes**
1. Select three functions with multi-cursor, capture. Three scopes.
2. Word mode, `First`. Each cursor moves to the first word in its own function.

**Delete inside scope**
1. Scope = lines 3–5. Delete line 4. Scope = lines 3–4 (shrinks).
2. Delete lines 3–4. Range covered, dropped; scope reverts to implicit.

## 6. Interactions with other Ki concepts

| Concept | Interaction | Obvious? |
|---|---|---|
| Selection modes | Define the unit; scope bounds them | Yes |
| Movements | First/Last use the scope; Next/Previous clamp at the edge | Yes for First/Last, needs a decision for Jump and Index (proposal: both restricted to in-scope units) |
| Local search | Restricted to scope | Yes |
| Global search | Scope does not apply in v1; relation to include/exclude globs is open (G) | **No** |
| Reveal | Restricted to scope units | Yes |
| Extend (`v`) | Extension can't leave the scope | Proposal; confirm |
| Multi-cursor | One scope per cursor (section 3) | Yes |
| Quickfix | Natural future source for multi-file scopes | **No**, deferred |
| File Explorer / prompts / pickers | Not affected: each is its own editor-like component with its own (empty) scope | Yes |
| Buffer switch | Scope is per buffer | Proposal; confirm |

## 7. Risks

- **Invisible state.** A scope with no visual indicator will feel like a bug. An indicator is a shipping requirement.
- **Stale scope after large refactors.** Mitigation: drop on full cover (section 4), and provide a one-key clear.
- **Key budget.** Capture/clear/pop need keys; this competes with the keymap discussions in [sources/zulip](../sources/zulip/README.md).

## 8. Suggested implementation order

1. Data type + capture/clear + edit tracking (unit tests from section 4).
2. First/Last in Line mode within a scope (the Swap Cursor motivation).
3. Generalize to the other modes via the matrix in [user-notes](./user-notes.md).
4. Scoped local search and Reveal.
5. Visual indicator.
6. Nesting/pop; multi-file scopes only if wanted.
