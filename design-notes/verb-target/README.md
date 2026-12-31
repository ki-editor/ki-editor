# Layers as verbs over targets

**Status:** Idea, revision 1. Not discussed with maintainers. Not implemented.

## Idea in one paragraph

Each momentary layer (Delete, Cut, Eat, Swap, Add Cursor, Paste, Duplicate, Open) is a verb, and the key pressed inside it names a target. Today each layer is a hand-written keymap that lists the movements again, so the layers support different movements. `JumpLandingAction` repeats the verb list, and `PriorChange` stands in for two more verbs. Making the target a value (`Apply(Verb, Target)`) turns this into one generated keymap and one explicit table of supported combinations. It also gives the [scope](../scope/README.md) work a single place to attach.

## Documents

| File | Purpose |
|---|---|
| [proposal.md](./proposal.md) | The model, three kinds of verb, what changes, examples, staging |
| [current-behavior.md](./current-behavior.md) | Verified facts: the layer matrix, duplicated verb lists, label drift |
| [user-notes.md](./user-notes.md) | Owner's prompts |

## Decision log

| # | Decision | Status |
|---|---|---|
| V1 | Layers are verbs. One dispatch, `Apply(Verb, Target)` | Proposed |
| V2 | Three kinds of verb: destination, span, gap | Proposed |
| V3 | Unsupported combinations are refused in one place and shown in the legend | Proposed |
| V4 | Tapping a layer key means `pick: Current` | Proposed (matches today) |
| V5 | Layer keymaps are generated from one table, with per-layer extras | Proposed |

## Open questions

| # | Question | Recommendation |
|---|---|---|
| VA | Jump's target mode inside Delete/Cut/Eat: current mode or Subword? | Current mode; ask maintainers why Subword |
| VB | Add `^` `v` to Delete and Cut? | Yes where Up/Down are siblings; refused in Syntax Node |
| VC | Jump for gap verbs (Paste, Duplicate, Open)? | Refuse in v1 |
| VD | One-off target mode inside layers? | Prototype after `supports` lands |
| VE | General repeat of the last `(Verb, Target)`? | Yes |
| VF | Placement of no-gap Paste/Open variants | Keep on current keys as `gap: None` |
| VG | Span verbs across files under a workspace-wide scope | Refuse |

## Small fix found along the way

The Buffer layer's `u` and `o` labels look swapped relative to their dispatches ([current behavior](./current-behavior.md#label-drift-in-the-buffer-layer)). It can be fixed on its own, independent of this topic.
