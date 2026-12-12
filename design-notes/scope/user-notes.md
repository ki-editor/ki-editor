# Selection scope: user's notes

This file preserves the user's framing and questions in their own words. It is not a feature specification.

## Current direction (still exploratory)

- Multi-cursor scope is multiple separate scopes, one per selection.
- Keep scope ranges separate while active selections move within them.
- Capture current selections as scope sources, regardless of how those selections were produced.
- Preserve the existing all-or-nothing behavior for movement across a selection set.
- The behavior of a captured scope when its contents are edited or deleted remains undecided.
- The main design focus is the scope concept itself, not resolving its consequences ahead of time.
- Main motivations: first/last line of a selection as an alternative to Swap Cursor/Swap Anchor, scope navigation, and scope actions such as search.

## User's framing, ideas, and nudges

Direct excerpts:

> "Currently is there a way to go to the last line of the selected syntax block?"

> "One of the ways currently is the swap cursor '/' i think. (what's the orthogonal concept to this in selection mode shift+/ right?). I am building a premise for a design with these questions. What is the current way to scope local search to a selection is there any?"

> "\"Scoping\". I am thinking maybe `d d` puts you in syntax node's scope? meaning if you press `a` after that and go to last, you go to the last line of the scope?"

> "the `d d` pattern isn't very flexible because you can't repeat key your way for extended selectiion."

> "Suppose I am in multi cursor and i selected a few non contiguos lines. then i set my scope to that? what all does this enable me to do."

> "scope activation, navigation boundary, range constraint. Think more about the connections with other primitives: local searching, file manager, the prompts or the other modules. the buffer editor, first {word, char, etc etc} of the selection scope/range constraint {syntax, search, extended or line, or etc}."

> "currently the scopes for the search action are local `n` and global `space`?"

> "what about the Reveal feature"

> "think about how scoping primitive interact with all these concepts in key, if the interaction is not obvious state it."

The First/Last domains that grew out of these notes are now in [proposal.md §2](./proposal.md#2-domains-ki-already-has).

## Multi-cursor

- Multiple cursors establish multiple separate scopes, one per selection.
- Captured scope boundaries remain separate from active selections that move within them.
- Movement keeps Ki's all-or-nothing behavior: if any cursor has no valid destination, no selections move (decision D5).

> "multicursor -> fixing scope is i think multiple seperate scopes."

> ~~"If a cursor has no valid next selection inside its own scope, just like in the file scope, it should not block all cursors' movements."~~
> *Superseded.* This was based on a wrong assumption about how file-scope movement works today. After checking (see "Movement with multiple selections" in [current behavior](./current-behavior.md)), the owner chose to keep the existing behavior:

> "follow the same behavior. the new features we add in key need to be
> 1. introduced in a way that it is by design consistent.
> 2. The features themselves combine so that we don't specifically have to adjust or design consistency into the feature."

> "in current file scope, verify how the multi cursor navigation boundary happens"

> "current thought: Capture the current selections, whatever produced them. But still exploring what happens if we delete a part from the scope, does the scope gets shrunk?"

> "Still exploring. What happens if i delete all lines and everything within a file scope."

> "still exploring. multi scopes is kind of like multiple files as scopes. so kind of like global scope. which brings another point in mind, with scope feature, we can scope global search to a set of files or something. although there might already be ways to do that. but as a natural extension and composability of the scope feature."

> "I don't understand. I don't know. I think I am more interested in designing a concept of scope rather than discuss and fix its consequenses before hand. the driving factor of the design is this: first/last line of the selection as an alternative to the swap cursor/anchor, scope searches, basically scope navigation and scope actions like search."

> "can you make a list of features in Ki.
>
> - Selection modes (word, syntax, line etc)
> - File manager
> - Reveal
> - popups and prompts
> - search
> - change theme
> - copy
>
> and so on. you can be hierarchical and detailed"

> "give me bulleted hierarchical list."

> "think about how scoping primitive interact with all these concepts in key, if the interaction is not obvious state it."

## Scope as a generalisation; Local and Global as selection modes

A later discussion. The brainstorm it led to is in [exploration-units.md](./exploration-units.md).

- Scope is valued as a generalisation and a source of consistency, even where a single combination is useless.
- Local/Global currently follow the contiguous (primary) vs non-contiguous (secondary) split.
- Selection modes already act like scopes; the open question is whether Local and Global can be selection modes.

> "I think even though nobody needs that, scope feature being a generalisation allows that among other enablements. Scoping is a consistentization and a generalisation that way! If user doesn't want to accidently move to next word and end up in another file he should not have set the scope to global right? the distinction between global and local are sort of made for contiguous or primary vs non-continguous aka secondary. I am thinking of this idea as a innocent but radical enablement."

> "I don't know what might get enabled with scoping and selection modes being more closer in Ki. Scopes Local/Global infused towards Selection modes."

> "Currently there is distinction between selection mode and Local/Global? We have already sort of thought about Selection modes as scopes: go to last line of Current function, etc maybe even navigate to the errors only in the current git hunk. But we can think of Local Global as selection modes? Local being the equivalent of selection the whole file? moving to the next selection is to move to the next file being whole selected?"

## Scope and movement overrides

The owner sees scope as part of the answer to per-mode movement overrides, such as Line's empty lines: "I think the scoping feature has some contribution awaiting to resolving this." The full quote and the resulting proposal are in the [movement rules topic](../movement-rules/user-notes.md).
