# Core movement rules: current behavior

Verified facts and history. The full per-mode table is the [movement matrix](../reference/movement-matrix.md).

## Line mode today

- `j` `l` move between non-empty lines.
- `i` `k` move to every line, including empty ones (test `up_down_movement` in [`line_trimmed.rs`](../../src/selection_mode/line_trimmed.rs)).
- `u` `o` move to the previous/next empty line. `LineTrimmed::next/previous` call `scan_for_empty_line`, which replaces the shared default.
- `y` `p` go to the first/last non-empty line of the file.

Without the override, `u` `o` would visit every line, which is exactly what `i` `k` do: the line is the grid's row, so "next unit including insignificant ones" and "nearest unit on the next line" coincide.

## How it got here

| When | What | Source |
|---|---|---|
| Before 2026-04-22 | Line `i` `k` jumped to the nearest empty line | Commit message of #1570 |
| 2026-04-19 | Blog post "Loosening Definitions": `u` `o` become "Prev/Next (Flexible)" instead of "Granular"; `j` `l` "Common"; `i` `k` "Gridwise" | [`docs/blog/2026-04-19-loosening-definitions.md`](../../docs/blog/2026-04-19-loosening-definitions.md) |
| 2026-04-22 | #1570 swaps Line `u` `o` with `i` `k`, so `i` `k` aren't surprising to new users. The message says empty-line movement "will be removed once we added the Paragraph selection mode" | `git show 88a6b3632` |
| After #1570 | #1578 simplifies Line previous/next to "navigate per empty line". Paragraph mode exists; Line's empty-line movement stayed | `git show 7cd2ad092` |
| 2026-05-21 to 2026-06-04 | Zulip thread. Agreed on 2026-05-26: `u o j l` assigned by frequency, `y p i k` by meaning, with `i` `k` vertical where possible. WJH proposed Line `j` `l` = every line, `i` `k` = empty lines, `u` `o` = parent lines; not implemented | [thread](../sources/zulip/re-evaluating-keymap-philosophy.md) |

The [Core Movements](../../docs/docs/normal-mode/core-movements.md) docs already describe `<` `>` as "flexible" and list Syntax Node (parent) and Quickfix (adjacent file) as exceptions to vertical Up/Down. The docs say Char First/Last is "the current subword"; the code uses the line.

## Facts that matter for a rule

- **Fine/Coarse is implemented once, in the shared defaults.** A position-based mode supplies a "meaningful unit at a position" lookup and an "any unit at a position" lookup. `j` `l` use the first, and `u` `o` use the second.
- **Paragraph mode derives empty-line movement.** An empty line is Paragraph's insignificant unit (a zero-width unit), so the default `u` `o` visit paragraphs and each empty line, with no Paragraph-specific movement code.
- **Iter-based modes have duplicate pairs.** Find, Diagnostic, Hunk, Mark, Local Quickfix and Custom have no insignificant units, and their `u` `o` call `j` `l` (`IterBasedSelectionMode::next`).
- **Global Quickfix already has outer movements.** `^` `v` go to the first entry of the previous/next file, and `<<` `>>` to the first entry of the previous/next line.
- **Overrides leak into layers.** In the [gap thread](../sources/zulip/gap-selection-mode.md), WJH noted that `v i` ("delete both sides") would clash with Line `i` going to empty lines.
- **Key space.** Shifted `y` `i` `p` `j` `k` `l` are bound in Normal mode (← Align, Join, Align →, Dedent, Break, Indent). No binding for `U` or `O` was found in [`keymap.rs`](../../src/keymap.rs).
