# Selection scope: cases for and against

A running ledger. Add a row whenever a discussion turns up a case on either side. Facts behind the "Today" column are in [current behavior](./current-behavior.md). Keys are Qwerty.

**How to read it.** Scope isn't meant to win single trips ([proposal §10](./proposal.md#10-alternatives-and-how-they-relate)). A case counts **for** scope when scope is reused, fences, replaces a special case with the general rule, or reaches across files. A case counts **against** when an existing feature is as cheap or cheaper, or when scope brings a new rule or risk.

## Cases for

| # | Want | Today | With scope | What scope adds |
|---|---|---|---|---|
| F1 | Step through search matches inside one class | Next continues into the next class without saying so. Multi-cursor split gives all matches at once, not one at a time | Capture the class. Next stops at its edge ([proposal §8](./proposal.md#8-worked-examples)) | Fence, reuse |
| F2 | Step through the errors in one function | Same as F1 | Capture the function. Diagnostics Next stays inside it | Fence, reuse |
| F3 | Errors in the current hunk (owner) | All at once only, by split | Diagnostic ⊂ Hunk | Fence, nested scopes ([exploration §3](./exploration-units.md#3-the-model-one-ladder-of-units), rule 6) |
| F4 | Last line, last word or Nth line of a function, more than once | Swap Cursor each time. Index counts from the start of the file | First, Last and Index measured inside the scope ([proposal §8](./proposal.md#8-worked-examples), table) | Reuse |
| F5 | Global search in a chosen set of files | Typed include/exclude globs | Capture the marked files or the quickfix files | File sets as a scope (D9) |
| F6 | Narrow a search, like `rg -l foo \| xargs rg bar` | No route | Capture the quickfix files, then search again | New capability |
| F7 | Last match in the current file while walking a global search | `v` `<` (`k` `u`), except in the last file, where `v` does nothing and you need `>\|`. Or `n t` `>\|`, after which `space t` jumps back to the old entry | Quickfix entry with scope = File, then `>\|`. Today's Global Quickfix is the same mode with scope = Workspace | Generalisation: the last-file exception and the lost position both go away. Not fewer keys (A2) |
| F8 | Jump inside a function, or across the whole file | Jump labels only the viewport | Jump uses the scope as its domain | Generalisation |
| F9 | Reveal or Add Cursor on everything in a region or a set of files | Global Reveal over the quickfix list | Reveal the scope | Generalisation |
| F10 | One meaning for First/Last | Each mode has its own container (Word → line, Subword → word, Line → file, ...) | Each container becomes that mode's default scope. One rule: first/last unit in the scope | Consistency |
| F11 | Move between files with the core movement keys | The Buffer layer, a separate keymap | File mode inside a file-set scope ([exploration U5](./exploration-units.md#8-open-questions)) | Removes a special layer |
| F12 | One movement for Line's empty lines, Global Quickfix's file jumps and sparse-mode `u` `o` | Mode-specific code in Line and Global Quickfix. `u` `o` duplicate `j` `l` in iter-based modes ([matrix](../reference/movement-matrix.md)) | Outer movement whose parent unit is the scope's unit ([movement rules §6](../movement-rules/proposal.md#6-what-scope-contributes)) | Generalisation: scope is the container that removes per-mode movement code |

## Cases against

| # | Case | Why it counts against | Response |
|---|---|---|---|
| A1 | One trip to the end of a container | Swap Cursor takes 2 keys. Scope takes 3–4 ([proposal §10](./proposal.md#10-alternatives-and-how-they-relate)) | Keep Swap Cursor. Scope isn't for single trips |
| A2 | Last match in this file during Global Quickfix (F7) | `k` `u` is 2 keys. Switching the scope and pressing `>\|` is no shorter | Accepted. F7's gain is consistency, not keys |
| A3 | Next word crosses into the next file under a Workspace scope | Nobody asked for it | Owner: a consequence of the generalisation, not a reason against it. Don't pick Workspace if you don't want it ([user notes](./user-notes.md#scope-as-a-generalisation-local-and-global-as-selection-modes)). Kept here so the trade-off stays visible |
| A4 | Ambient state | A second thing to track while pressing keys. A forgotten scope turns movements into no-ops | Indicator, edge feedback, announced dissolve ([proposal §5](./proposal.md#5-the-fence-leaving-is-never-silent), [§11](./proposal.md#11-risks)) |
| A5 | Capturing a container defined by meaning | "The function" can be several Parent presses away | A future "select enclosing symbol" ([proposal §11](./proposal.md#11-risks)) |
| A6 | Key budget | Capture, Select scope, Dissolve, Capture global, and later Narrow, Add, Exclude, Pop | Capture and Dissolve get one key each. The rest wait (open question E) |
| A7 | Span verbs across files | Delete, Cut or Eat towards a target in another file has no meaning, so it needs a refusal | One refusal in `Verb::supports` ([verb-target VG](../verb-target/proposal.md#9-decision-log-and-open-questions)). It's a rule for one pair, which the [conventions](../README.md#conventions) try to avoid |
| A8 | "All" over the workspace in dense modes | Every word in the workspace is expensive | Progress feedback and cancel ([exploration U8](./exploration-units.md#8-open-questions)) |
| A9 | Two models of Global | D8 keeps local and global tiers independent. The ladder merges them | Owner decides (U3) |
| A10 | Edit tracking | Scope inherits `apply_edit`'s front-overlap issue and equal-range drop. Format-on-save triggers both | Fix `apply_edit` in separate PRs ([proposal §7](./proposal.md#7-edit-tracking)) |
| A11 | Split already covers many of the same wants | Multi-cursor split gives every match or error in a selection at once | Scope is the one-at-a-time counterpart. Select scope + split converts between them ([proposal §10](./proposal.md#10-alternatives-and-how-they-relate)) |
| A12 | Scope alone doesn't settle the keymap | Scope supplies a container, but not the keys for outer movement or where gaps are ([movement rules §6](../movement-rules/proposal.md#6-what-scope-contributes)) | Those come from the movement rules topic (open questions MB, ME) |

## What the ledger says so far

- No case for scope rests on saving keys on one trip. The ones that hold are fences (F1–F3), reuse (F4), file sets (F5, F6) and generalisations that remove special cases (F7, F10, F11, F12).
- The heaviest cases against are ambient state (A4) and the key budget (A6). Both are about how scope is presented, not whether the model is right.
