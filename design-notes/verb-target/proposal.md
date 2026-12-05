# Layers as verbs over targets: proposal

Status: idea, revision 1. Not yet discussed with maintainers. Facts are in [current behavior](./current-behavior.md).

## 1. The idea

Each momentary layer is a **verb**. The key pressed inside it names a **target**. Today every layer is a separate keymap with its own list of movements. Instead, make the target a value and have one dispatch:

```
Target = { mode:  current | an override SelectionMode
           pick:  Left | Right | Previous | Next | Up | Down | First | Last
                | Current | Jump | All
           scope: see ../scope/exploration-units.md }

Verb   = Move | Extend | AddCursor | Delete | Cut | Eat | Swap
       | Paste | Duplicate | Open | Reveal | Mark

DispatchEditor::Apply(Verb, Target)
```

Holding a layer key sets a pending verb. Any input that produces a target completes it: a core movement or Jump, and later a selection-mode key (§3). Tapping the key with no target means `pick: Current`, which is what Delete One, Replace and Change already do.

> **Invariant.** Every verb is defined over the same target vocabulary. A (verb, mode, pick) combination without a meaning is refused in one place, `Verb::supports`, and the legend shows it as unavailable.

The model standardises how a target is *named*. Each verb keeps its own *meaning*: Delete still selects the target afterwards, and Eat still replaces everything in between.

## 2. Three kinds of verb

The verbs don't all use the target the same way:

| Kind | Verbs | What the target is |
|---|---|---|
| **Destination** | Move, AddCursor, Swap, Reveal, Mark | Where to go or act. Only the target selection matters |
| **Span** | Delete, Cut, Eat, Extend | One end of a range. The range from the current selection to the target matters |
| **Gap** | Paste, Duplicate, Open | A side, plus the neighbour whose gap is copied. The content goes next to the current selection |

This explains most of the holes in today's table ([current behavior](./current-behavior.md#eight-layers-take-a-movement-like-argument)):

- Jump and First/Last are natural for destination and span verbs, but not for gap verbs.
- `^` `v` work for span verbs when Up/Down are sibling movements (Line), and not when Up is a container (Syntax Node parent).

So the model doesn't close every gap. Its gain is that the table becomes **one explicit `supports` table** instead of eight keymaps that happen to differ.

## 3. What changes

| Today | With the model |
|---|---|
| Eight hand-written layer keymaps | One generator: a movement table × a label template (`"Delete >>"`, `"<< Add Curs"`), plus per-layer extras such as Replace History or Delete Cursor |
| `JumpLandingAction` repeats the verb list | Jump is a pick. The landing action is the pending verb |
| `PriorChange` (`EnterMultiCursorMode`, `EnableSelectionExtension`) | AddCursor and Extend are verbs |
| Jump's target mode differs by layer (current mode or Subword) | One rule |
| Holes are implicit; nobody can tell a deliberate gap from an oversight | `Verb::supports(mode, pick)` refuses explicitly, and the legend shows it |
| Labels can drift from dispatches (Buffer layer `u`/`o`) | Labels are generated, so they can't drift |
| `GetGapMovement` and `*Vertically(Direction)` | Gap verbs read side and gap source from the pick. `^` `v` means vertical with indentation. No-gap variants are `gap: None` on their current keys |

**New capabilities, later:**

- **A one-off target mode.** Inside a layer, a selection-mode key sets the target's mode for this action only. In Line mode, hold Delete, pick "next Error", and stay in Line mode afterwards. Today you switch to Diagnostic mode and stay there.
- **A general repeat.** Every action is a `(Verb, Target)` value, so "repeat last action" replays the pair. The only repeat in the editor/app today is `RepeatSearch`.

## 4. Verbs and scope

If targets gain a scope wider than one file (see the [scope exploration](../scope/exploration-units.md)):

| Kind | With a workspace-wide scope |
|---|---|
| Destination | Works. Move = quickfix navigation, AddCursor on all = Global Multicursor, Reveal on all = Global Reveal (all three exist). AddCursor + Next across files is new |
| Span | Undefined when the range would cross a file. Refuse (open question VG) |
| Gap | Unaffected: the content goes next to the current selection |

## 5. Worked examples

**Delete `^` in Line mode**

```
alpha     # 1
beta      # 2  ← selection
gamma     # 3
```

Today there's no key. This assumes Line `^` is vertical movement over every line, as it is today ([movement rules](../movement-rules/current-behavior.md#line-mode-today)). With the model, Delete `^` is supported in Line mode: it deletes `beta` and the gap up to `alpha`, then selects `alpha`. In Syntax Node, Delete `^` is refused, because Up is the parent, and the legend shows it as unavailable.

**One Jump rule**

Today, hold Swap then Jump labels targets in the current mode. Hold Delete then Jump labels Subword targets. With the model, both label targets in the same mode (open question VA).

**A one-off target mode**

In Line mode, with a selection on line 3 and an error on line 9: hold Delete, choose Error as the target mode, then `>`. Everything from line 3 up to the error is deleted and the error is selected, as Delete does today. The sticky mode is still Line, so the next `>` moves by line.

**Repeat**

`Delete >>` in Word mode, then Repeat: the next word goes too, with no layer key held.

## 6. Backward compatibility

- **Stage 1 (the generator)** changes no behaviour, except fixing the swapped Buffer-layer labels.
- **One Jump rule** changes what Jump labels inside Delete, Cut or Eat, if the rule is "current mode". That is visible to users.
- **Removing `PriorChange`** is internal.
- **New bindings** (`^` `v` in Delete and Cut) use keys that are unbound in those layers today.

## 7. Risks

- **Per-layer extras.** Paste's `y` `p` (Replace History) and Multi-cursor's `h` `;` `n` `m` `space` are not targets. The generator has to allow extras without bringing back hand-written drift.
- **Ergonomics.** Picking a target mode while holding a layer key adds keys. It needs a prototype.
- **Layers that aren't verbs over selections.** Buffer, Movement History and Undo/Redo stay outside this model. The Buffer layer may later become File-mode Move (see the [scope exploration](../scope/exploration-units.md)).

## 8. Implementation order

1. Add a `Verb` enum and `Apply(Verb, Movement)`. Generate the eight layer keymaps from one table with per-layer extras. Fix the Buffer-layer labels.
2. Replace `JumpLandingAction` with `Verb`, and decide the Jump mode rule (VA).
3. Replace `PriorChange` with the AddCursor and Extend verbs.
4. Add `Verb::supports(mode, pick)`, and show refusals in the legend. Add the `^` `v` bindings that pass (VB).
5. Add the one-off target mode inside layers (VD), and the general repeat (VE).
6. Add a scope to `Target` (see the scope topic).

## 9. Decision log and open questions

### Decisions

| # | Decision | Status |
|---|---|---|
| V1 | Layers are verbs. One dispatch, `Apply(Verb, Target)` | Proposed |
| V2 | Three kinds of verb: destination, span, gap | Proposed |
| V3 | Unsupported (verb, mode, pick) combinations are refused in one place and shown in the legend | Proposed |
| V4 | Tapping a layer key means `pick: Current` | Proposed (matches today) |
| V5 | Layer keymaps are generated from one movement table and a label template, with per-layer extras | Proposed |

### Open questions

| # | Question | Recommendation |
|---|---|---|
| VA | Which mode does Jump use inside span layers: the current mode, or Subword as today? | Current mode, like Normal-mode Jump. Ask the maintainers why Delete/Cut/Eat chose Subword first |
| VB | Add `^` `v` to Delete and Cut? | Yes, where Up/Down are sibling movements (Line, Word); refused where Up is a container (Syntax Node) |
| VC | Should Jump mean anything for gap verbs, such as "paste next to the target using its gap"? | Refuse in v1. Revisit if someone asks for it |
| VD | Is a one-off target mode inside layers worth the extra keys? | Prototype after stage 4 |
| VE | General repeat that replays the last `(Verb, Target)`? | Yes. It's cheap once V1 lands |
| VF | Where do the no-gap Paste/Open variants (`;`, `h`) live? | Keep them on their keys as `gap: None` |
| VG | Span verbs whose range would cross files under a workspace-wide scope | Refuse |
