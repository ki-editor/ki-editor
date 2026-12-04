# Ki feature map

> **Disclaimer:** This list may be inexhaustive. It is a working inventory based on the project documentation and the features discussed so far, not a complete or authoritative specification.

- **Core interaction model**
  - Pair a selection mode (what counts as a unit) with a movement (which unit).
  - Apply actions to one or more selections.
  - Positional, keyboard-layout-agnostic keymaps.
  - Components, including prompts and completion dropdowns, use editor-like interactions.
  - Reference: [Core Concepts](../../docs/docs/core-concepts.md)

- **Selection and navigation**
  - **Primary selection modes**
    - Syntax Node (coarse and fine)
    - Line and Full Line
    - Word and Big Word
    - Subword, Character, Paragraph
    - Reference: [Primary Selection Modes](../../docs/docs/normal-mode/selection-modes/primary.md)
  - **Core movements**
    - Left/Right, Previous/Next, Up/Down
    - First/Last, Jump, Index, Parent Line, Current
    - Movement behavior depends on selection mode.
    - Reference: [Core Movements](../../docs/docs/normal-mode/core-movements.md)
  - **Secondary selection modes**
    - Local and global search selections
    - LSP diagnostics and locations
    - Git hunks, Quickfix entries, Marks
    - Repeat the last secondary selection mode
    - Reference: [Secondary Selection Modes](../../docs/docs/normal-mode/selection-modes/secondary.md)

- **Editing actions**
  - Insert, change, delete, cut, copy, paste, replace
  - Open between selections, join, break, indent, dedent, align
  - Text transformations, including casing, wrap/unwrap, and comments
  - Surround text; select inside/around or change delimiters
  - Save, with formatting when available
  - Reference: [Actions](../../docs/docs/normal-mode/actions.md)

- **Selection-changing submodes and momentary layers**
  - Extend selections and adjust their endpoints.
  - Multi-cursor: add and manage cursors; apply supported actions at multiple positions.
  - Delete, Cut, Copy/Duplicate, Paste, Open, Eat, Swap, and related layers.
  - References: [Submodes](../../docs/docs/sub-modes/index.md), [Momentary Layers](../../docs/docs/momentary-layers/index.md)

- **Search and replacement**
  - Literal, Regex, AST-Grep, and Naming Convention Agnostic search modes.
  - Case, whole-word, and strict options.
  - Search the current selection or clipboard; repeat the last search.
  - Local search is in the current file; global search is across the project.
  - Replacement patterns, replace all, and global include/exclude globs.
  - Reference: [Search in Ki](../../docs/docs/normal-mode/search-config.md)

- **Quickfix, Reveal, and global multi-cursor**
  - Quickfix lists collect locations such as global search and LSP results.
  - Reveal selections, cursors, marks, and global Quickfix entries.
  - Global multi-cursor can place cursors at Quickfix results across files.
  - References: [Global Reveal and Multi-cursor](../../docs/docs/global-reveal-and-multicursor.md), [Space Menu](../../docs/docs/normal-mode/space-menu.md)

- **Prompts, pickers, and menus**
  - Text-input prompts and prompt history.
  - Pickers for files, themes, Git status, LSP symbols, and Quickfix entries.
  - Space menu for context actions, project navigation, and editor commands.
  - Completion dropdowns and completion information.
  - References: [Prompt](../../docs/docs/prompt.md), [Space Menu](../../docs/docs/normal-mode/space-menu.md)

- **Files and project navigation**
  - File Explorer: open, add, duplicate, move/rename, refresh, delete paths.
  - File and buffer pickers; switch between opened buffers.
  - Mark files and navigate between them.
  - Git status, branch picker, hunks, and blame.
  - Reference: [File Explorer](../../docs/docs/file-explorer.md)

- **Language features**
  - Tree-sitter syntax-node selection and syntax-aware editing.
  - LSP completions, hover, code actions, rename.
  - Definitions, declarations, implementations, references, type definitions, calls.
  - Diagnostics and severity-based selection.

- **Insert mode and view controls**
  - Text input, completion navigation, word/subword deletion.
  - View alignment, window cycling and closing.
  - Movement history; swap cursor or selection anchor.
  - System clipboard and editor clipboard history.
  - References: [Insert Mode](../../docs/docs/insert-mode.md), [Universal Keybindings](../../docs/docs/universal-keybindings.md)

- **Themes, configuration, and integrations**
  - Theme picker and syntax-highlighting themes.
  - Language-specific formatter, Tree-sitter grammar, and LSP settings.
  - VS Code and JetBrains integrations are present in the repository.
  - Reference: [Themes](../../docs/docs/themes.md)

- **Scoping discussion**
  - Main motivation: first/last line of a selection as an alternative to Swap Cursor/Swap Anchor; scope navigation and scope actions such as search.
  - Current design work is about the concept of scope, before deciding its consequences and edge behavior.
  - Local/global are existing search scopes: current file/project.
  - A narrower scope such as a syntax node, extended range, or multiple selected lines has been discussed, but is not an existing general-purpose scope feature.
  - Current design direction: multi-cursor selections would establish multiple separate scopes.
  - Scope ranges remain separate from the active selections that move within them; the current selections, whatever produced them, are the proposed source of those ranges.
  - Movement across multiple scoped selections should preserve current all-or-nothing behavior: if any selection has no valid destination, none move.
  - First/Last has a proposed universal meaning: find the first/last unit of the active selection mode inside the active scope. Examples include first/last word in a line, syntax node, selected range, or file; first/last line in a syntax node or selected range; and first/last search match in a captured scope.
  - Scope and unit mode should compose as two independent dimensions rather than as special movement implementations. Character, subword, word, line, paragraph, syntax node, search, Quickfix, Git hunk, diagnostic, and mark modes can all operate inside file, line, paragraph, syntax-node, range, or multi-capture scopes.
  - Edit tracking for captured scopes is unresolved. Existing range behavior shrinks ranges for contained deletions and invalidates a range fully covered by an edit; file scope itself remains when the buffer is empty.
  - Scoping global search to a set of files has also been raised as a possible application, but cross-file behavior is not the current design focus.
  - Global search already has include/exclude file globs; whether a reusable scope should compose with or generalize that mechanism is open.
  - New scope behavior should preserve Ki's existing interaction semantics and compose with selection modes, movements, search, Reveal, and actions rather than requiring feature-specific consistency rules.
  - See the [scope topic](../scope/README.md), including the [proposal](../scope/proposal.md).
