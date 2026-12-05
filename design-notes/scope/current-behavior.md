# Selection scope: current behavior observed

Repository observations gathered during the discussion. These describe current documented/keymapped behavior, not a proposed design.

- **Cursor/anchor**
  - `/` is **Swap Cursor**.
  - `?` is **Swap Anchor** for selection extension.
  - Reference: [Other Movements](../../docs/docs/normal-mode/other-movements.md)

- **Search**
  - Local search is scoped to the current file; global search searches across the project.
  - `n` opens local secondary-selection modes; `space` exposes global secondary-selection modes.
  - `n d` / `space d` opens a search prompt.
  - `n D` / `space D` pre-fills the search prompt with the current selection text. This does not restrict the search to that selection.
  - `n f` / `space f` searches for the current selection in the corresponding local/global scope.
  - No general range-bounded local search feature was found in the behavior/docs inspected.
  - Global search configuration supports include and exclude file globs; this is a file-pattern filter, distinct from a reusable set of file/range scopes.
  - References: [Secondary Selection Modes](../../docs/docs/normal-mode/selection-modes/secondary.md), [Actions](../../docs/docs/normal-mode/actions.md)
  - Global search configuration reference: [Search in Ki](../../docs/docs/normal-mode/search-config.md)

- **Syntax Node and movement**
  - Syntax Node mode is Tree-sitter based and has coarse/fine variants.
  - The documented First/Last meaning for Syntax Node is first/last named sibling, not the last line of the selected node.
  - References: [Primary Selection Modes](../../docs/docs/normal-mode/selection-modes/primary.md), [Core Movements](../../docs/docs/normal-mode/core-movements.md)

- **Reveal**
  - Reveal Selection lays out viewports based on selections exposed by the current selection mode.
  - Reveal Cursor and Reveal Mark show cursor and mark locations.
  - Global Reveal can display Quickfix entries across files.
  - References: [Space Menu: Reveal](../../docs/docs/normal-mode/space-menu.md), [Global Reveal and Multi-cursor](../../docs/docs/global-reveal-and-multicursor.md)

- **Core model and components**
  - Ki documents selection modes and movements as composable primitives.
  - Ki describes components, including prompts and completion dropdowns, as editors.
  - References: [Core Concepts](../../docs/docs/core-concepts.md), [Prompt](../../docs/docs/prompt.md)

- **First/Last and implicit domains**
  - First/Last is currently mode-specific: it does not always mean first/last in the file.
  - Character mode: first/last character of the current line ([`Character::first/last`](../../src/selection_mode/character.rs), test `first_last_of_line`). Note: the [Core Movements](../../docs/docs/normal-mode/core-movements.md) table says "current subword"; the docs are stale.
  - Subword mode: first/last subword of the current word.
  - Word mode: first/last word of the current line.
  - Line and Full Line: first/last non-empty or complete line of the current file.
  - Paragraph: first/last paragraph of the current file.
  - Syntax Node: first/last named sibling in the current syntax context.
  - Fine Syntax Node: sibling/child navigation in the fine syntax context.
  - Quickfix: first/last entry of the whole Quickfix list.
  - These implicit domains are the behavior to generalize. With scopes, the desired invariant is: First/Last finds the first/last unit of the active selection mode inside the active scope.
  - See [proposal §2](./proposal.md#2-domains-ki-already-has) for how these become default domains.

- **Movement with multiple selections**
  - In Normal mode, a movement is generated separately for every current selection.
  - The generated selection set is all-or-nothing: if any selection has no result for that movement, no updated set is returned, and none of the selections move.
  - This is implemented by [`SelectionSet::generate`](../../src/selection.rs) collecting optional results through [`NonEmptyTryCollectOption`](../../src/non_empty_extensions.rs); [`Editor::select`](../../src/components/editor/mod.rs) leaves the set unchanged when generation returns `None`.
  - MultiCursor mode is different: movement adds a selection from the active selection rather than moving all existing selections. After the cursor-adding action returns to Normal mode, subsequent movements move all selections.
  - References: [`Editor::handle_movement`](../../src/components/editor/mod.rs), [`Editor::add_cursor`](../../src/components/editor/mod.rs), [multi-cursor movement test](../../src/components/test_editor.rs)

- **Range updates after edits**
  - A range shifts when an edit is before it and shrinks or expands when the edited range is contained within it.
  - An insertion exactly at either boundary does not grow the range: at the start it shifts the range, at the end it leaves it unchanged.
  - An edit overlapping the back of a range clips it to `range.start..edit.start`. An edit overlapping the front returns `edit.end..range.end` **without applying the edit's offset**, which looks wrong: range `10..20`, delete `5..15` (offset −10) yields `15..20` instead of `5..10`. The test `trim_front_if_edited_range_intersects_front` asserts this unshifted result (`apply_edit(10..20, &(0..12), 3) == 12..20`, while the surviving text is at `15..23`), so it is either intentional or a bug the test locks in. Ask the maintainers.
  - An edit that fully covers a `CharIndexRange` invalidates that range. `SelectionSet::apply_edit` handles an invalidated selection by clamping it to a valid buffer position.
  - References: [`CharIndexRange::apply_edit`](../../src/char_index_range.rs), [`SelectionSet::apply_edit`](../../src/selection.rs)

- **Deleting all file contents**
  - The file/buffer remains open when its contents are deleted; the buffer can be empty and still have an empty selection/cursor.
  - A test deletes all lines and expects empty content and an empty selection: [test](../../src/components/test_editor.rs).
  - File scope is currently an implicit current-buffer domain, not a stored text range. The lifecycle of a new selection-derived scope after complete deletion is undecided.

- **Local, Global and scope-like behavior elsewhere**
  - The only explicit scope type is `enum Scope { Local, Global }` in [`app.rs`](../../src/app.rs). Full inventory of modes and scopes, explicit and implicit: [selection modes and scopes](../reference/selection-modes-and-scopes.md).
  - Local and Global run through different machinery. A Local secondary mode sets a `SelectionMode` on the editor. A Global one fills the quickfix list and walks it in `GlobalMode::QuickfixListItem` ([`context.rs`](../../src/context.rs)). See `secondary_selection_modes_keybindings` in [`keymap.rs`](../../src/keymap.rs).
  - Only secondary modes have a Global form. Primary modes are always local.
  - Global Quickfix gives core movements their own meanings: `^` `v` = first entry of the previous/next file, `<<` `>>` = first entry of the previous/next line. Local Find is directional, Global Find is not. Reference: [Secondary Selection Modes](../../docs/docs/normal-mode/selection-modes/secondary.md).
  - Global Quickfix has no key for the last entry in the current file. `^` `v` move between file groups and do nothing at the first or last file (`change_group_index` in [`dropdown_sync.rs`](../../src/components/dropdown_sync.rs)), so `v` `<` reaches the current file's last entry everywhere except in the last file.
  - Moving in Local Quickfix (`n t`) doesn't update the quickfix list position. Returning with `space t` goes back to the entry you were on before switching, because `set_global_mode` in [`app.rs`](../../src/app.rs) applies `Movement::Current`, which leaves the position unchanged.
  - The Buffer layer already moves between marked files with the core movement keys (`CycleMarkedFile(Movement)` in `buffer_keymap`, [`keymap.rs`](../../src/keymap.rs)). Its `u`/`o` labels look swapped relative to their dispatches.
  - Global Multicursor sends every editor action to every editor (`handle_dispatch_editor` in [`multibuffer/global_multicursor.rs`](../../src/multibuffer/global_multicursor.rs)). Its documented limits are about changing the cursor set across files, not about which actions run.
  - Jump inside Delete, Cut and Eat labels Subword targets. Jump in Normal mode, Swap and Add Cursor uses the current mode. See [verb-target current behavior](../verb-target/current-behavior.md).
