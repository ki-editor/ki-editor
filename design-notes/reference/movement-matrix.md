# Core movement matrix

What each core movement pair does in each selection mode, checked against the code on 2026-12-05 (`master` at `e3d32323d`). Keys are Qwerty.

Each cell is marked:

- **R**: the shared default in [`selection_mode/mod.rs`](../../src/selection_mode/mod.rs). The mode supplies only its units.
- **M**: mode-specific movement code.

## The shared defaults

Selection modes come in two kinds ([`selection.rs`](../../src/selection.rs), `get_selection_mode_trait_object`).

| Pair | Position-based modes (`PositionBasedSelectionMode`) | Iter-based modes (`IterBasedSelectionMode`) |
|---|---|---|
| `<<` `>>` (`j` `l`) | Previous/next **meaningful** unit | Previous/next unit |
| `<` `>` (`u` `o`) | Previous/next unit, **including insignificant ones** | **Same as `j` `l`** (`next` calls `right`) |
| `^` `v` (`i` `k`) | Nearest unit on the line above/below, keeping a sticky column | Nearest unit on the line above/below |
| `\|<` `>\|` (`y` `p`) | First/last meaningful unit of the buffer | First/last meaningful unit of the buffer |

A position-based mode defines two lookups: the *meaningful* unit at a position and *any* unit at a position. Fine/Coarse is exactly this split: `j` `l` use the first lookup, `u` `o` the second.

## Per mode

| Mode | `j` `l` | `u` `o` | `i` `k` | `y` `p` |
|---|---|---|---|---|
| Char | R. Every char counts as meaningful, so this steps through every char | **M**: first/last non-whitespace char of the line ([`character.rs`](../../src/selection_mode/character.rs)) | R | **M**: first/last char of the line (the docs say subword; the docs are stale) |
| Subword | R | R | R | **M**: first/last subword of the word |
| Word, Big Word | R. Words, skipping symbols | R. Words and symbols | R | **M** (Word): first/last word of the line |
| Line | R. Non-empty lines | **M**: empty lines only (`scan_for_empty_line` in [`line_trimmed.rs`](../../src/selection_mode/line_trimmed.rs)) | R. Every line, including empty ones | R. First/last non-empty line of the file |
| Full Line | R | **M**: groups of empty lines ([`line_full.rs`](../../src/selection_mode/line_full.rs)) | R | R |
| Paragraph | R. Paragraphs | R. Paragraphs **and each empty line** between them (an empty line is a zero-width unit, [`paragraph.rs`](../../src/selection_mode/paragraph.rs)) | R | R |
| Syntax Node (coarse, fine) | **M**: named siblings | **M**: all siblings, including anonymous ones such as `,` | **M**: parent / child ([`syntax_node.rs`](../../src/selection_mode/syntax_node.rs)) | First/last named sibling, from the mode's meaningful set |
| Find, Diagnostic, Hunk, Mark, Local Quickfix, Custom | R | R, so **the same as `j` `l`** | R | R |
| Global Quickfix (not a selection mode; `GlobalMode`) | **M**: first entry of the previous/next line | **M**: previous/next entry | **M**: first entry of the previous/next file | **M**: first/last entry of the whole list ([`dropdown_sync.rs`](../../src/components/dropdown_sync.rs), `apply_movement`) |

## What the matrix shows

- **Mode-specific code** sits in five places: Char `u` `o` and `y` `p`, Subword and Word `y` `p`, Line and Full Line `u` `o`, Syntax Node, and Global Quickfix. The `y` `p` cases set each mode's First/Last container, which the [scope topic](../scope/proposal.md#2-domains-ki-already-has) turns into default domains.
- **Duplicate pairs.** In every iter-based mode, `u` `o` do exactly what `j` `l` do. In Line mode the default `u` `o` would equal `i` `k`, because the line is the grid's row. Line's empty-line code fills that slot.
- **Empty-line movement already falls out of Fine/Coarse in Paragraph mode.** An empty line is Paragraph's insignificant unit, so the default `u` `o` reach each one with no Paragraph-specific movement code.
- **Today's per-mode `u` `o` code is of three kinds.**
  - Char: first/last *meaningful* unit of the container.
  - Line and Full Line: insignificant units only.
  - Iter-based modes: nothing, so the pair duplicates `j` `l`.

  No single rule produces all three ([movement rules proposal](../movement-rules/proposal.md)).
