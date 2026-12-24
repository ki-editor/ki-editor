# Design notes

Working notes for Ki features that are still in the design stage. Nothing here is a spec until its topic's `README.md` says **Accepted**.

## Layout

```
design-notes/
  README.md          this file: index and conventions
  reference/         stable background about Ki as it is today
  <topic>/           one folder per design topic
    README.md          status, decision log, open questions (start here)
    current-behavior.md  what the code/docs do today (verified, with links)
    user-notes.md        the owner's framing, in their own words (not a spec)
    proposal.md          the proposed design, with worked examples
    exploration-*.md     brainstorms not yet folded into the proposal (optional)
    cases.md             ledger of cases for and against the design (optional)
  sources/           raw material (e.g. Zulip thread text)
```

## Topics

| Topic | Status | Start at |
|---|---|---|
| Selection scope | Proposal rev 2 drafted; multi-cursor decided, keys deferred; unit-ladder exploration added | [scope/README.md](./scope/README.md) |
| Layers as verbs over targets | Idea, rev 1 | [verb-target/README.md](./verb-target/README.md) |
| Core movement rules | Idea, rev 1 | [movement-rules/README.md](./movement-rules/README.md) |

## Reference

- [Ki feature map](./reference/feature-map.md): inventory of Ki features (inexhaustive).
- [Core movement matrix](./reference/movement-matrix.md): what each movement pair does in each mode, and which cells are mode-specific code.
- [Selection modes and scopes](./reference/selection-modes-and-scopes.md): every selection mode with its key, the explicit and implicit scopes, and how Local and Global differ underneath.
- [Zulip source threads](./sources/zulip/README.md): extracted text that motivated the scope work.

## Conventions

- **Separate facts, wishes and proposals.** `current-behavior.md` is verified fact and links to code. `user-notes.md` is the owner's intent. `proposal.md` is what we suggest. Don't mix them.
- **Every proposal ends with a decision log and open questions**, each with a recommendation, so the owner can answer them one by one.
- **Backward compatibility is stated explicitly.** Say what existing behavior changes, or that none does.
- **Prefer composition over special cases.** A good design here is one where two features combine without a rule written for that pair.
- **Worked examples over prose.** Each rule gets a small before/after example, which can become a test later.
- Links are relative. From a topic folder, docs are at `../../docs/docs/` and code at `../../src/`.
