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

## First/Last matrix

The scope and unit mode are separate dimensions. The desired invariant is:

> First/Last means the first/last unit of the active selection mode within the active scope.

The current implementation is not yet consistent with this invariant. For example, First/Last in Word mode currently means the first/last word of the current line, rather than the first/last word of the file or a captured selection-derived scope.

Examples:

| Scope | Character | Subword | Word | Line | Paragraph | Syntax Node | Search/Result |
|---|---|---|---|---|---|---|---|
| File | First/last character of file | First/last subword of file | First/last word of file | First/last line of file | First/last paragraph of file | First/last top-level unit or range-contained node | First/last match or entry in file |
| Current line | First/last character of line | First/last subword of line | First/last word of line | The current line | N/A unless the paragraph is on this line | First/last syntax node on line | First/last match on line |
| Current word/identifier | First/last character of word | First/last subword of identifier | The current word | N/A | N/A | First/last node contained in word | First/last match in word |
| Paragraph | First/last character of paragraph | First/last subword of paragraph | First/last word of paragraph | First/last line of paragraph | The current paragraph | First/last node contained in paragraph | First/last match in paragraph |
| Syntax node | First/last character of node | First/last subword of node | First/last word of node | First/last line of node | First/last paragraph of node | First/last child/sibling or contained node | First/last match in node |
| Captured selection/range | First/last character in range | First/last subword in range | First/last word in range | First/last line in range | First/last paragraph in range | First/last node contained in range | First/last match in range |
| Multiple captures | Apply the same operation independently to each captured scope | Apply independently | Apply independently | Apply independently | Apply independently | Apply independently | Apply independently |

This is a scope-by-unit matrix, not a list of special commands. Syntax mode, for example, should answer "first/last syntax node" according to the active scope. It should not be redefined as "first/last line" unless Line mode is active.

## Multi-cursor interpretation

- Multiple cursors establish multiple separate scopes.
- Each scope has independent first/last navigation.
- If an independent cursor has no valid unit, it need not block other cursors.
- If the same operation is represented as normal multi-selection movement, preserve Ki's all-or-nothing behavior: if any cursor has no valid destination, no selections move.
- Captured scope boundaries remain separate from active selections that move within them.

> "multicursor -> fixing scope is i think multiple seperate scopes."

> "If a cursor has no valid next selection inside its own scope, just like in the file scope, it should not block all cursors' movements."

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
