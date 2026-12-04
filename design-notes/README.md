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
  sources/           raw material (e.g. Zulip thread text)
```

## Topics

| Topic | Status | Start at |
|---|---|---|
| Selection scope | Proposal drafted; multi-cursor decided, keys deferred | [scope/README.md](./scope/README.md) |

## Reference

- [Ki feature map](./reference/feature-map.md): inventory of Ki features (inexhaustive).
- [Zulip source threads](./sources/zulip/README.md): extracted text that motivated the scope work.

## Conventions

- **Separate facts, wishes and proposals.** `current-behavior.md` is verified fact and links to code. `user-notes.md` is the owner's intent. `proposal.md` is what we suggest. Don't mix them.
- **Every proposal ends with a decision log and open questions**, each with a recommendation, so the owner can answer them one by one.
- **Backward compatibility is stated explicitly.** Say what existing behavior changes, or that none does.
- **Prefer composition over special cases.** A good design here is one where two features combine without a rule written for that pair.
- **Worked examples over prose.** Each rule gets a small before/after example, which can become a test later.
- Links are relative. From a topic folder, docs are at `../../docs/docs/` and code at `../../src/`.
