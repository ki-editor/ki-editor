# Selection modes and scopes: inventory

Facts about Ki as it is today, checked against `master` at `ce91c778a`. Keys are QWERTY positions. For what each mode's First/Last means, see "First/Last and implicit domains" in [scope current behavior](../scope/current-behavior.md).

## Primary selection modes (contiguous)

Bound in `keymap_primary_selection_modes` in [`keymap.rs`](../../src/keymap.rs). The enum is `SelectionMode` in [`selection.rs`](../../src/selection.rs).

| Key | Mode | Label | Enum variant |
|---|---|---|---|
| `a` | Line (trimmed) | LINE | `Line` |
| `A` | Full Line | LINE* | `LineFull` |
| `d` | Syntax Node (coarse) | NODE | `SyntaxNode` |
| `D` | Syntax Node (fine) | NODE* | `SyntaxNodeFine` |
| `s` | Word | WORD | `Word` |
| `S` | Big Word | WORD* | `BigWord` |
| `w` | Subword | SUBWORD | `Subword` |
| `W` | Character | CHAR | `Character` |
| `E` | Paragraph | PARAGRAPH | `Paragraph` |

**Modes with no key of their own**

| Mode | What it is | Where |
|---|---|---|
| Custom (`CUSTM`) | The current selection is the only unit. Set after paste and some other edits | [`custom.rs`](../../src/selection_mode/custom.rs) |
| Find `{ search }` | The mode every search produces. The backend comes from search config: literal, regex, AST-grep, naming-convention-agnostic | [`regex.rs`](../../src/selection_mode/regex.rs), [`ast_grep.rs`](../../src/selection_mode/ast_grep.rs), [`naming_convention_agnostic.rs`](../../src/selection_mode/naming_convention_agnostic.rs) |
| TopNode, SyntaxToken | Helpers used inside Syntax Node. Not user-facing | [`syntax_node.rs`](../../src/selection_mode/syntax_node.rs) |

## Secondary selection modes (non-contiguous)

Local modes sit under `n`, Global ones under `space`. Both come from `secondary_selection_modes_keybindings` in [`keymap.rs`](../../src/keymap.rs), which takes a `Scope` argument.

| Group | Key | Mode | Local | Global |
|---|---|---|---|---|
| Search | `d` | Search | ✓ | ✓ |
| | `D` | With (prompt pre-filled with the selection) | ✓ | ✓ |
| | `r` | Repeat Search | ✓ | ✓ |
| | `y` | One (find one character) | ✓ | ✗ |
| | `Y` | Int | ✓ | ✗ |
| Diagnostics | `a` `s` `w` `q` `Q` | All, Error, Warn, Hint, Info | ✓ | ✓ |
| LSP locations | `x` `X` `b` `c` | Def, Decl, Impl, Type | ✓ (rarely useful) | ✓ |
| | `v` `V` | Ref−, Ref+ | ✓ | ✓ |
| | `z` `Z` | In Calls, Out Calls | ✓ | ✓ |
| Git | `g` `G` | Hunk@ (vs current branch), Hunk^ (vs main) | ✓ | ✓ |
| Marks | `e` | Mark | ✓ | ✓ |
| Quickfix | `t` | Quickfix | ✓ (`LocalQuickfix`: entries in this file) | ✓ (walks the whole list) |
| Meta | `n` | Repeat last secondary mode | ✓ | ✓ (Shift layer, per [docs](../../docs/docs/normal-mode/selection-modes/secondary.md)) |

On the Normal layer, `f` (Search This) and `F` (Search Clipboard) search for the current selection or the clipboard.

### Local and Global work differently underneath

| | Local | Global |
|---|---|---|
| What the key does | Sets a `SelectionMode` on the editor (`SetSelectionModeWithPriorChange`) | Fills the quickfix list (`SetQuickfixList`, `GetRepoGitHunks`, LSP requests with `Scope::Global`), then walks it in `GlobalMode::QuickfixListItem` ([`context.rs`](../../src/context.rs)) |
| Where the state lives | `SelectionSet.mode`, per editor | The app context |
| Direction | Directional: with no match under the cursor, jumps to the nearest match in the chosen direction | Not directional |
| `<` `>` | Previous/next unit of the mode | Previous/next entry |
| `<<` `>>` | The mode's own meaning | First entry of the previous/next **line** |
| `^` `v` | The mode's own meaning | First entry of the previous/next **file** |

Direction and quickfix movement come from [Secondary Selection Modes](../../docs/docs/normal-mode/selection-modes/secondary.md).

## Scopes

### Explicit: only two

`enum Scope { Local, Global }` in [`app.rs`](../../src/app.rs) (line 4304). It is used by:

- the secondary modes above
- the search prompt, Repeat Search, and Search This/Clipboard
- Replace with pattern (`ReplaceWithPattern(Scope)`)
- LSP location requests

### Implicit: behave like scopes, but aren't called that

| Hidden scope | What it bounds | Where |
|---|---|---|
| Viewport | Jump labels only visible targets | `visible_line_ranges` in [`editor/mod.rs`](../../src/components/editor/mod.rs); `jumps()` in [`selection_mode/mod.rs`](../../src/selection_mode/mod.rs) |
| Current selection | Multi-cursor "split by mode" keeps only units fully inside each selection. Keep/Remove Match filter within the selections | `set_selection_mode` in [`editor/mod.rs`](../../src/components/editor/mod.rs) |
| Per-mode containers | First/Last: Word and Character → line, Subword → word, Line and Paragraph → file, Syntax Node → siblings | [scope current behavior](../scope/current-behavior.md) |
| Marked files | Buffer layer: `CycleMarkedFile(Movement)` | `buffer_keymap` in [`keymap.rs`](../../src/keymap.rs) |
| Path globs | Global search include/exclude | `include_glob` / `exclude_glob` in [`context.rs`](../../src/context.rs) |
| Quickfix list | Ranges across files. Local Quickfix is that list restricted to the current file | [`quickfix_list.rs`](../../src/quickfix_list.rs) |
| Changed files, files with diagnostics | What Global Hunk and Global Diagnostic actually cover | `GetRepoGitHunks`, `QuickfixListType::Diagnostic` |
| History | Movement history layer, Alternate file | `movement_history_keymap` in [`keymap.rs`](../../src/keymap.rs) |

## Containers that already move like selection modes

These use the core movement keys over units that aren't text units:

| Feature | Unit | Movements |
|---|---|---|
| Buffer layer | A marked file | `<<` `>>` `<` `>` `\|<` `>\|` via `CycleMarkedFile(Movement)` |
| Global Quickfix | A quickfix entry, grouped by line and file | `<` `>` per entry; `<<` `>>` per line; `^` `v` per file |
| Movement history layer | A past selection | Back/forward |
