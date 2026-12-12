# Layers as verbs: current behavior

Facts checked against `master` at `ce91c778a`. Keys are QWERTY positions. Line numbers refer to [`keymap.rs`](../../src/keymap.rs) unless stated.

## Eight layers take a movement-like argument

Each layer is a hand-written keymap, and each one lists the movements again in its own way.

| Layer | Keymap function | Argument | `^` `v` | `<<` `>>` `<` `>` | `\|<` `>\|` | Jump | Jump's target mode |
|---|---|---|---|---|---|---|---|
| Add Cursor | `multicursor_momentary_layer_keymap` (887) | `Movement` | ✓ | ✓ | ✓ | ✓ | current mode |
| Swap | `swap_keymap` (1610) | `Movement` | ✓ | ✓ | ✓ | ✓ | current mode |
| Eat | `eat_keymap` (1664) | `Movement` | ✓ | ✓ | ✓ | ✓ | Subword |
| Cut | `cut_keymap` (1842) | `Movement` | ✗ | ✓ | ✓ | ✓ | Subword |
| Delete | `delete_keymap` (1972) | `Movement` | ✗ | ✓ | ✓ | ✓ | Subword |
| Paste | `paste_keymap` (1726) | `GetGapMovement`, plus `PasteVertically(Direction)` | separate variant | ✓ | ✗ (`y` `p` are Replace History) | ✗ | n/a |
| Duplicate | `duplicate_keymap` (1794) | `GetGapMovement`, plus `DuplicateVertically(Direction)` | separate variant | ✓ | ✗ | ✗ | n/a |
| Open | `open_keymap` (2016) | `GetGapMovement`, plus `OpenVertically(Direction)` | separate variant | ✓ | ✗ | ✗ | n/a |

Normal-mode movement (`keymap_core_movements`, 999) has every movement, and its Jump uses the current mode.

Notes:

- **Jump's target mode depends on the layer.** Each Jump binding passes `use_current_selection_mode`: `true` for Normal, Add Cursor and Swap, `false` for Eat, Cut and Delete. When it is `false`, `get_selection_mode_trait_object` falls back to `SelectionMode::Subword` ([`editor/mod.rs`](../../src/components/editor/mod.rs), line 1121).
- **Delete and Cut have no `^` `v`.** This may be deliberate. In Syntax Node, Up is the parent, which contains the selection, so "the gap between the selection and the target" doesn't exist. In Line mode the same movement would make sense.
- **Paste, Duplicate and Open use the movement differently.** The movement picks a *side* and the *neighbour whose gap is copied*, not a destination. So Jump and First/Last have no obvious meaning there. Their no-gap variants (`;` and `h`, `AfterWithoutGap` / `BeforeWithoutGap`) sit outside the movement keys.
- **Every layer uses the current selection mode for its movement.** To delete up to the next diagnostic, you switch to Diagnostic mode first, then use Delete. A layer can't use a different mode for one action without changing the sticky mode.
- **Only Multi-cursor gives a selection-mode key a meaning inside the layer:** split each selection by the new mode ([docs](../../docs/docs/momentary-layers/multi-cursor-mol.mdx)).

## The verb list is written out twice

`JumpLandingAction` in [`keymap_override/jump.rs`](../../src/keymap_override/jump.rs) (line 15) repeats the verbs: `MoveSelection`, `Swap`, `AddCursor`, `DeleteWithMovement`, `CutWithMovement`, `Eat`. Paste, Duplicate and Open have no entry.

Jump support was added one verb at a time, for example `3b5b4a7d6` (Jump inside Delete/Cut/Eat), `3a2e2829c` and `b6dd5a453` (Jump Swap / Jump Add Cursor return to Normal mode).

## `PriorChange` stands in for two verbs

`enum PriorChange { EnterMultiCursorMode, EnableSelectionExtension }` in [`editor/mod.rs`](../../src/components/editor/mod.rs) (line 70) means "apply this movement, but in multi-cursor or extend style". It is carried by:

- `MoveSelectionWithPriorChange`
- `SetSelectionModeWithPriorChange`
- `ShowJumps { prior_change, .. }`
- `RepeatSearch(.., Option<PriorChange>)`

## One dispatch variant per verb and argument shape

`DispatchEditor` in [`editor/mod.rs`](../../src/components/editor/mod.rs) (line 5320):

| Argument shape | Variants |
|---|---|
| `Movement` | `MoveSelection`, `DeleteWithMovement`, `CutWithMovement`, `SwapWithMovement`, `AddCursorWithMovement`, `Eat` |
| `GetGapMovement` | `PasteWithMovement`, `DuplicateWithMovement`, `Open` |
| `Direction` (vertical) | `PasteVertically`, `DuplicateVertically`, `OpenVertically` |
| None (tap) | `DeleteOne`, `CutOne`, `Change`, `ReplaceWithCopiedText` |

## Label drift in the Buffer layer

In `buffer_keymap` (1886), `u` sends `CycleMarkedFile(Movement::Previous)` but is labelled "Marked File >", and `o` sends `Next` but is labelled "< Marked File". Every other layer labels `u` as `<` and `o` as `>`. The labels look swapped.

## Global Multicursor already runs every verb across files

`handle_dispatch_editor` in [`multibuffer/global_multicursor.rs`](../../src/multibuffer/global_multicursor.rs) (line 234) sends every `DispatchEditor` to every editor while Global Multicursor is active and a `SuggestiveEditor` has focus. The [documented limits](../../docs/docs/global-reveal-and-multicursor.md) are about changing the set of cursors across files: adding cursors with movements, splitting by mode.

`Multibuffer` in [`multibuffer/mod.rs`](../../src/multibuffer/mod.rs) has two variants, `GlobalReveal` and `GlobalMulticursor`. They render the same way and differ mainly in which `Reveal` they pass (`CurrentSelectionMode` or `Cursor`).
