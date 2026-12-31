# Scope exploration: Local and Global as selection modes

Status: exploration, not part of [proposal revision 2](./proposal.md). It records a brainstorm so each piece can be accepted, merged into the proposal, or dropped. No behaviour change is proposed here; §7 says what would change if it were adopted.

Facts used here are in the [selection modes and scopes inventory](../reference/selection-modes-and-scopes.md) and [current behavior](./current-behavior.md). Cases for and against are collected in the [ledger](./cases.md).

## 1. Starting point

The owner's framing, in their words in [user notes](./user-notes.md#scope-as-a-generalisation-local-and-global-as-selection-modes):

- Scope is a generalisation even where one combination is useless. If you don't want "next word" to cross into another file, don't pick a global scope.
- Today Local/Global follows the contiguous (primary) vs non-contiguous (secondary) split.
- Selection modes already act as scopes ("last line of the current function", "errors in the current hunk"). The question is the reverse: **can Local and Global be selection modes?** Local would be the whole file selected, and Next would select the next file.

## 2. Evidence that Ki already treats containers as units

| # | Existing behaviour | Read as |
|---|---|---|
| 1 | The Buffer layer moves between marked files with `CycleMarkedFile(Movement)`, using the core movement keys | **File** as a selection mode, scoped to marked files |
| 2 | Global Quickfix: `^` `v` = first entry of the previous/next file; `<<` `>>` = first entry of the previous/next line | **Scope movements**: move the outer unit (file, line) by one, then land on the first inner unit |
| 3 | Custom mode: the current selection is the only unit | A **frozen scope** used as a mode |
| 4 | Per-mode First/Last containers (Word → line, Subword → word, Line → file) | **Dynamic default scopes**, one per mode |
| 5 | Multi-cursor split keeps units fully inside each selection | Mode inside a scope, applied in parallel (proposal §10) |
| 6 | "Last in X" ([Zulip](../sources/zulip/feature-last-in-x.md)) | First/Last in the X that contains the cursor: a one-shot dynamic scope (proposal §10) |
| 7 | The position table pairs Change with Rename File ([Core Concepts](../../docs/docs/core-concepts.md)) | File operations already sit on text-verb keys |

## 3. The model: one ladder of units

```
Workspace ⊃ Directory ⊃ File ⊃ TopNode ⊃ Paragraph / Hunk ⊃ Line ⊃ Word ⊃ Subword ⊃ Char

sparse units sit anywhere on it: Diagnostic, Search match, Ref, Mark, Quickfix entry
file sets sit beside Workspace: marked files, changed files, quickfix files, glob matches
```

**Rules**

1. Any unit with an extent can be a **scope**. Any unit you can step through can be a **mode**. A target is *mode ⊂ scope*.
2. **Local means scope = File. Global means scope = Workspace.** The `n` and `space` prefixes become two presets on the ladder.
3. **One boundary rule: movement stops at the scope's edge.** This is the fence of proposal §5. Crossing a boundary isn't a separate setting; you get it by choosing a larger scope. "Next word" at the end of a file goes to the next file exactly when the scope is Workspace.
4. **Inner and outer movement.** An inner movement steps the mode's unit inside the scope. An outer movement moves the scope to its next sibling and lands on the first inner unit. Quickfix `^` `v` is an outer movement (§2, row 2). Which keys carry outer movement is open (U11).
5. **Dynamic and frozen scopes.**
   - Dynamic: a unit *type*, such as "the function I'm in", recomputed as the cursor moves. Today's Local is dynamic, because Local follows you to another file. Per-mode First/Last containers are dynamic (§2, row 4).
   - Frozen: captured ranges. Proposal revision 2's Capture produces these.
6. **Scopes nest.** Error ⊂ Hunk ⊂ Changed files.

This is the missing part of Rob Pike's structural regular expressions, which [Core Concepts](../../docs/docs/core-concepts.md) already cites. Split-by-mode is Pike's `x`, Keep/Remove Match are `g` and `v`, and scope adds sam's "dot as the domain".

**Which units can play which role**

| Unit | As mode | As scope |
|---|---|---|
| Char, Subword | ✓ | ✗ (nothing inside) |
| Word, Line, Paragraph, Syntax Node | ✓ | ✓ |
| Hunk, Diagnostic, Ref, Search match, Mark, Quickfix entry | ✓ | ✓ (their ranges) |
| Selection (Custom) | ✓ (one unit) | ✓ (frozen) |
| Viewport | ✓ (next viewport = page down, absorbing `ScrollPageUp/Down`) | ✓ (what Jump uses today) |
| File | ✓ (the Buffer layer, generalised) | ✓ (= Local) |
| Directory | ✓ (`^` `v` = parent/child, like Syntax Node; see U11) | ✓ |
| Workspace | one unit | ✓ (= Global) |
| File sets: marked, changed, quickfix, glob | ✓ | ✓ |

## 4. What becomes possible

| Want | Target |
|---|---|
| Last line of the current function | Line, `>\|`, scope = Syntax Node (function) |
| Errors in the current hunk | Diagnostic(Error) ⊂ Hunk. Add Cursor on all gives cursors on just those errors |
| References inside this function | Ref ⊂ Syntax Node |
| TODOs only in changed files | Search ⊂ Changed files, then Reveal |
| Narrow a quickfix list | Search ⊂ Quickfix gives a new list, like piping `rg` into `rg` (proposal §8 does this with files) |
| Jump inside a function, or across the whole file | Jump with scope = Syntax Node or File instead of Viewport |
| Replace with pattern inside any scope | `ReplaceWithPattern(Scope)` already takes the enum |
| Read the workspace as one stream | Word or Line ⊂ Workspace. Reveal that scope and you have a multibuffer |
| File and directory operations as ordinary verbs | Delete, Cut, Paste, Duplicate, Change on File units: delete, move, copy, duplicate, rename. Paste a File into a Directory: move |
| Fewer special cases | Buffer layer = File ⊂ Marked files. Search globs = a scope that diagnostics, hunks and Add Cursor can also use |

## 5. Scope and verbs

With the verb kinds from the [verb-target proposal](../verb-target/proposal.md#2-three-kinds-of-verb):

| Verb kind | Scope larger than one file |
|---|---|
| Destination (Move, AddCursor, Swap, Reveal, Mark) | Works. Three of these exist already: quickfix navigation, Global Multicursor, Global Reveal. AddCursor + Next across files (adding cursors one at a time across files) is new and is listed as unsupported today |
| Span (Delete, Cut, Eat, Extend) | Undefined when the range would cross a file. Refuse |
| Gap (Paste, Duplicate, Open) | Unaffected |

## 6. Two meanings of "Global"

"Global" covers two different things today:

1. **Search domain**: where candidates are looked for. A scope on the target captures this.
2. **Selection domain**: where the cursors live, in one buffer or many. This is Global Multicursor and `Multibuffer`.

Most rough edges of global mode are in the second one. `handle_dispatch_editor` already sends every verb to every editor, so local verbs already work across files. What's missing is changing the cursor set across file boundaries ([verb-target current behavior](../verb-target/current-behavior.md#global-multicursor-already-runs-every-verb-across-files)).

The concept that would generalise the second meaning is **a selection set over a multibuffer**: a selection is `(path, range)`, and Global becomes Local applied to a multibuffer. That would fold together the two `Multibuffer` variants, `GlobalMode`, the broadcast loop, and Global Multicursor's unsupported list. It's a much larger change, so it's recorded here and left for a separate topic (U10).

## 7. Relation to proposal revision 2

| Revision 2 | This exploration | Fit |
|---|---|---|
| D1: scope is a captured range set | Frozen scope. Adds dynamic (unit-typed) scopes | Extends |
| D2: with no scope, each feature keeps its default domain | Default domains are dynamic scopes, one per mode and feature | Reframes, same behaviour |
| D3: only units fully inside count | Same | Same |
| D5: multi-cursor movement is all-or-nothing | Same | Same |
| D6: effective domain = the range containing the cursor | A dynamic scope is the unit containing the cursor | Same rule, generalised |
| D8: local and global tiers are independent | One ladder. Local and Global are two rungs | **Conflict.** On the ladder, a Workspace scope does fence local movement (next word crosses files). D8 says the tiers never affect each other |
| D9: global sources are file marks, quickfix files, the current file | File sets are units on the ladder (marked, changed, quickfix, glob) | Extends |
| §10: "Last in X" as a later front end | A one-shot dynamic scope | Same idea |
| Q: capture File Explorer folders | Directory is a unit | Extends |

**If adopted:** no default behaviour changes. `n` and `space` keep their meaning as the File and Workspace presets. The visible changes are new modes (File, later Directory), new scopes, and, if U3 goes that way, Workspace scope affecting local movement.

## 8. Open questions

| # | Question | Recommendation |
|---|---|---|
| U1 | Adopt the ladder as the model behind revision 2? | Yes, as the conceptual model. Ship revision 2's frozen local scope first: it is the ladder's Selection rung |
| U2 | Dynamic (unit-typed) scopes in v1? | After v1. "Last in X" is their first front end |
| U3 | D8 conflict: keep tiers independent, or let a Workspace scope fence local movement? | Owner decides. The ladder implies merging them. Suggest keeping D8 for v1 and revisiting when File/Workspace modes exist |
| U4 | File order in Workspace and file-set scopes | Workspace: depth-first tree order, matching File Explorer. File sets keep their own order (quickfix order, mark order) |
| U5 | File as a selection mode | Yes, as the first experiment: the Buffer layer's movements over marked files, later over the workspace |
| U6 | Directory as a selection mode | Later. Needs path marks that accept directories (proposal Q) |
| U7 | Viewport as a selection mode (absorbing page up/down) | Speculative. Later |
| U8 | Cost of "All" over the workspace in dense modes (every word) | Allowed by the generalisation rule. Needs progress feedback and a way to cancel |
| U9 | Keys for choosing a scope | Deferred with proposal E. A candidate that needs no new vocabulary: hold a scope key, then press any selection-mode key to use that unit as the scope |
| U10 | Selection sets over a multibuffer (§6) | A separate topic, later |
| U11 | Which keys carry outer movement (rule 4) and Directory parent/child (U6)? The [keymap thread](../sources/zulip/re-evaluating-keymap-philosophy.md) (2026-05-26) split the keys into `u` `o` `j` `l` by frequency and `y` `p` `i` `k` by meaning, with `i` `k` vertical where possible. This exploration puts both movements on `^` `v`. Today's [Core Movements](../../docs/docs/normal-mode/core-movements.md) already lists two exceptions to vertical Up/Down, Syntax Node (parent) and Quickfix (adjacent file), and both are container movements | Owner decides. Option A: define `^` `v` as "the matching unit in the adjacent container". Grid movement is the case where the container is the line, Quickfix's is the file, and outer movement follows. Line-mode `i` `k` would then step by paragraph, which goes against keeping arrow-key meanings. Option B: keep `^` `v` vertical and give outer movement other keys. [Movement rules](../movement-rules/proposal.md#5-candidate-rules) compares both: option A is R3, and R2 puts outer movement on `u` `o` wherever they would duplicate another pair |

## 9. Smallest experiments

Two small changes, one for each direction:

1. **Scope → mode.** Add File as a real selection mode whose movements are the Buffer layer's, over marked files.
2. **Mode → scope.** Let First, Last and Jump respect a frozen scope taken from the current selection. This is steps 2–3 of proposal §12.

If both feel natural to use, the ladder is worth building out.
