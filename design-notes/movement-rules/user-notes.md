# Core movement rules: user's notes

The owner's framing, in their own words. It is not a feature specification.

## From this design discussion (2026-12)

> "I still think about why i/k is not grid based movement but a literal override to navigate to empty line. this ties to another saved zulip chat about gap movement or something. I believe this acceptance of inconsistency is not ok. we should have generalising principles not overrides and exceptions. I think i/k navigating to empty line is pragmatic but i think it is implemented and designed as a concept that is an override: we didn't rethink some bigger concepts to make i/k economical by design. The mechanics were constrained because of the desired results. The dynamics were not redesigned to emerge the expected behavior. I think the scoping feature has some contribution awaiting to resolving this."

> "I still think similarly that the u/o i/l being fine/coarse design is helpful."

Note: today the empty-line override is on `u` `o`, not `i` `k` ([current behavior](./current-behavior.md#line-mode-today)). It was on `i` `k` before #1570, and WJH's 2026-05-26 proposal would move it back there.

## From the keymap thread (2026-05)

Owner's statements from the [thread](../sources/zulip/re-evaluating-keymap-philosophy.md) that this topic builds on:

- **Change the rule, not the mode.**
  > "If the rules produce the same action, we can think about changing-the-rule, but making an exception to the rule is not changing-the-rule"
- **On "flexible" movements.**
  > "Flexible is just Inconsistent in a trench coat."
- **Derivability.**
  > "Empty line movement is not a derivable feature of the line mode."

  > "derivable meaning even if we put it on the u/o in qwerty, it isn't in Positional Coherence with u/o of other modes."
- **A better category.**
  > "we come up with `Meaningful, Insignificant, Meaningless` categorization"

  Later, agreeing with WJH that a better category than Fine/Coarse is needed:

  > "I am also starting to develop that feeling."
- **Reachability.**
  > "The way coarse and fine worked together ensured provably that non meaningless elements of a selection mode are always easily accessible."

  > "By accidental design may we not make it impossible or unergonomic to navigate to otherwise common selections."
- **Who decides.**
  > "Then who decides what is common movements? Who decides wether on Char mode u/o is first character of line or first character of Word?"
- **Composition.**
  > "Combinatoric needs consistency as fuel, otherwise learning the editor is not a combinatoric process rather a memorization and muscle memory process."
