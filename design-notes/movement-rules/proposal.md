# Core movement rules: proposal

Status: idea, revision 1. Facts are in [current behavior](./current-behavior.md) and the [movement matrix](../reference/movement-matrix.md). The owner's framing is in [user notes](./user-notes.md).

## 1. The problem

Ki has four core movement pairs: `j` `l`, `u` `o`, `i` `k` and `y` `p`. They are meant to keep their meaning in every selection mode, so that learning one mode teaches the others. Two pressures break this:

- **Duplicates.** Some modes have fewer distinct movements than pairs. In Line mode, "next unit including insignificant ones" and "nearest unit on the next line" are the same movement, because the line is the grid's row. In every iter-based mode (Find, Diagnostic, Hunk, Mark), `u` `o` do exactly what `j` `l` do.
- **Wants.** Users want movements the shared rule doesn't produce: empty lines in Line mode, the first non-whitespace char of a line, parent lines.

Today each case is settled with mode-specific movement code, in five places (matrix). In the May 2026 thread the maintainers agreed to assign `u o j l` by frequency and `y p i k` by meaning. That accepts per-mode meanings for `u o j l`.

This proposal takes the owner's position from that thread: when a rule gives a bad result, change the rule, don't add an exception. The goal is to **derive** the wanted movements from shared rules over facts each mode supplies, so that no mode needs movement code of its own.

## 2. The criterion: derive, don't override

A movement is acceptable when one rule, shared by all modes, produces it from data the mode supplies. A mode supplies three facts:

1. **Its units, split into meaningful and insignificant.** This is the owner's Meaningful/Insignificant categorisation. Word: words / symbols. Line: non-empty lines / empty lines. Paragraph: paragraphs / empty lines. Syntax Node: named / anonymous nodes. Iter-based modes: no insignificant units.
2. **Its parent unit:** the unit one rung up the [ladder of units](../scope/exploration-units.md#3-the-model-one-ladder-of-units). Line's is Paragraph, Word's is Line, and a Quickfix entry's is its file.
3. **Its default scope:** the domain First/Last use. Today that's each mode's container, which the [scope proposal](../scope/proposal.md#2-domains-ki-already-has) turns into default domains.

Behaviour lives in shared code. Fine/Coarse already works this way for position-based modes: each mode supplies "meaningful unit at a position" and "any unit at a position", and the shared code does the rest. That's why it feels consistent. Paragraph mode shows it working: an empty line is Paragraph's insignificant unit, so the default `u` `o` reach every empty line with no Paragraph-specific code.

**Why this answers "who decides".** Under frequency, someone decides what `o` does in each mode, and different people decide differently (the thread's parent-line vs empty-line poll split one against three). Under this criterion, mode authors decide only facts about text, such as "an empty line is insignificant in Paragraph mode". Facts like that are much harder to dispute than "`o` should go to X".

## 3. Properties every proposal must pass

These turn the thread's arguments into checks. A keymap proposal is judged against them; frequency only breaks ties between proposals that pass.

| # | Property | Source | Today |
|---|---|---|---|
| P1 | **Reachability.** Every unit can be reached by repeating one pair | Owner (2026-05-26), with the third-empty-line example | Holds |
| P2 | **Skipping.** Meaningful units can be reached without stopping on insignificant ones | Owner: the reason for Fine/Coarse | Holds (`j` `l`) |
| P3 | **Direction.** `i` `k` move up and down on screen | Riolku; agreed 2026-05-26 | Holds, except Syntax Node (parent/child) |
| P4 | **Extremes.** `y` `p` go to the first/last unit of the default scope | Scope topic | Holds through per-mode containers |
| P5 | **No duplicates.** No two pairs do the same thing in a mode, unless the mode has nothing else to offer | Tamo | Fails in iter-based modes |
| P6 | **No mode-specific movement code.** Modes supply data; shared code supplies behaviour | Owner | Fails in five places |
| P7 | **Same meaning in every layer.** A movement means the same inside Delete, Cut, Swap and the rest | [Gap thread](../sources/zulip/gap-selection-mode.md) (`v i` clash) | At risk wherever an override exists: a new layer binding can clash with a mode's special meaning |

## 4. Movement roles

A role is what a movement does, independent of the key it sits on.

| Role | Meaning | Where it exists today |
|---|---|---|
| Inner coarse | Previous/next meaningful unit | `j` `l` |
| Inner fine | Previous/next unit, including insignificant ones | `u` `o` |
| Vertical | Nearest unit on the line above/below | `i` `k` |
| Extremes | First/last unit of the default scope | `y` `p` |
| **Outer** | Previous/next parent unit. Coarse: land on its first unit. Fine: land on the gap, the insignificant unit between parent units | Global Quickfix `^` `v` (parent = file) and `<<` `>>` (parent = line); rule 4 of the [scope exploration](../scope/exploration-units.md#3-the-model-one-ladder-of-units) |

Outer is the role Ki is missing as a general concept. Take Line mode with Paragraph as its parent: fine outer lands on the next empty line. That's today's Line `u` `o`, now produced by a role rather than by Line code.

## 5. Candidate rules

| | R1: Complement | R2: Outer movement in duplicate pairs | R3: Vertical = adjacent parent unit |
|---|---|---|---|
| **Rule** | `u` `o` move between insignificant units only | Where `u` `o` would duplicate another pair, they carry outer movement | `i` `k` go to the matching unit in the adjacent parent unit |
| Line empty lines | Derived | Derived (fine outer, parent = Paragraph) | Not derived; `i` `k` step by paragraph |
| Char `u` `o` (today: first/last non-whitespace of the line) | Changes: whitespace chars, or nothing if every char is meaningful | Changes: first char of the previous/next subword (MC) | Not addressed |
| Iter-based `u` `o` (today: duplicate) | Dead pair (no insignificant units) | Outer movement, once a parent unit exists (MD) | Still a duplicate |
| Word, Paragraph, Syntax Node `u` `o` | Change: symbols / empty lines / anonymous nodes only | Unchanged | Unchanged |
| Global Quickfix `^` `v` | — | An instance of outer movement | An instance of vertical |
| P1 Reachability | Holds, but runs of mixed units need alternating keys | Holds | Holds |
| P3 Direction | Holds | Holds | **Fails** in Line mode |
| P5 No duplicates | Dead pairs instead of duplicates | Holds | Fails |
| P6 No mode-specific code | Holds | Holds | Char and Line still need code |

**Recommendation: R2.** The reasons:

1. **It's the only candidate that removes Line's movement code and keeps Line behaving exactly as today.**
2. **It fills the duplicate pairs** in iter-based modes with a movement they don't have.
3. **It's one mechanism in three places.** Global Quickfix's file and line jumps, the scope exploration's outer movement and Line's empty lines become the same role.
4. **It keeps Fine/Coarse where it does real work:** Word, Subword, Paragraph, Syntax Node.

**Costs.**

- Char's `u` `o` change (MC).
- Outer movement has no key yet in modes without a duplicate pair (MB).
- "Duplicate pair" is a rule about where a role goes, which some will read as an exception in disguise. The answer is that it's stated once for every mode, it follows from P5, and it can be checked mechanically (MF).

R1 is worth a prototype for comparison, because it's the simplest rule that also derives Line. R3 is recorded because it removes the Quickfix exception from the docs, but it fails P3.

## 6. What scope contributes

The owner's intuition is that scope has a part to play here. It does: **scope supplies the container**, the missing piece that makes Line's empty lines and Quickfix's file jumps instances of one movement.

- **The parent unit becomes a value.** With a [dynamic scope](../scope/exploration-units.md#3-the-model-one-ladder-of-units) set, the parent unit is the scope's unit; otherwise it's the mode's ladder parent. In Line mode with the scope set to Syntax Node (function), outer movement steps from the gap before one function to the gap before the next, without switching to Syntax Node mode. In Diagnostic mode with the scope set to Hunk, outer movement goes to the first error of the next hunk.
- **The default scope becomes a value.** First/Last (P4) are measured inside the scope ([scope proposal](../scope/proposal.md)).
- **Limits.** Scope doesn't choose keys, and it doesn't define gaps. Gaps come from each mode's unit split.

## 7. Enforcement and configuration

- **Verb-target.** Roles are the `pick` values of the [verb-target proposal](../verb-target/proposal.md). The legend is generated from roles and `Verb::supports`, so the matrix stops being hand-maintained. P7 then holds by construction, because layers take roles, not mode-specific movements.
- **Configuration by role.** The thread moved towards configurable keybindings. Binding keys to roles, with modes supplying data, keeps configuration consistent too: what a mode does differently is visible as data, not hidden in code.

## 8. Worked examples

**Line mode: same result, no Line code**

```
fn a() {      # 1
    x();      # 2  ← selection
}             # 3
              # 4  (empty)
fn b() {      # 5
```

- Today, `o` goes to line 4 through `scan_for_empty_line`.
- With R2, Line's `u` `o` would duplicate `i` `k`, so they carry outer movement. Fine outer, with Paragraph (lines 1–3) as the parent, lands on the gap after it: line 4. The result is the same.
- `l` (inner coarse) skips line 4 and goes to line 5. `k` (vertical) goes to line 3.

**Diagnostic mode with a Hunk scope**

```
hunk H1: error e1, error e2
hunk H2: error e3
```

With the selection on e1, `l` goes to e2. Today `o` also goes to e2, a duplicate. With R2 and the scope set to Hunk, `o` goes to e3, the first error of the next hunk.

**The third-empty-line example (P1)**

```
Bar
(empty)       ← 1st
Hello
(empty)       ← 2nd
(empty)       ← 3rd
(empty)       ← 4th
Foo           ← start
(empty)
```

Under R2, `i` `k` still visit every line, so `i` `i` reaches the third empty line. WJH's 2026-05-26 proposal passes P1 only after its `j` `l` stop skipping empty lines, as discussed in the thread.

**Global Quickfix**

`v` (first entry of the next file) is outer movement with File as the parent. Only the docs change: it is listed as an instance of a role, not as an exception to Up/Down.

## 9. Backward compatibility

- **Line and Full Line:** unchanged. Full Line's insignificant unit is a run of empty lines, which keeps its group-wise `u` `o`.
- **Word, Subword, Paragraph, Syntax Node:** unchanged.
- **Iter-based modes:** `u` `o` stop duplicating `j` `l` and become outer movement, but only once they have a parent unit (MD). Until then, nothing changes.
- **Char:** `u` `o` change (MC).
- **Global Quickfix:** unchanged. The docs reclassify it.
- **Docs:** Core Movements replaces the "flexible" wording for `<` `>` with the roles.

## 10. Risks

- **An exception in disguise.** "`u` `o` carry outer movement where they would duplicate" can read as a per-mode rule. Mitigation: it's one sentence for every mode, it follows from P5, and a test can check it.
- **Char regression.** Users who rely on `u` `o` for the first/last non-whitespace char lose it unless MC finds it a role.
- **Contested data instead of contested keys.** Choosing Line's parent (paragraph or indentation block) is still a debate, but it's about the structure of text, not about taste in keys.
- **Agreement.** The 2026-05-26 agreement assigns `u o j l` by frequency. This proposal keeps "`y p i k` by meaning" and replaces frequency with roles, using frequency as the tie-breaker.

## 11. Implementation order

1. Encode the matrix as tests: one assertion per mode and pair, marking shared vs mode-specific. This makes P6 visible without changing behaviour.
2. Add the data to modes: the parent unit (Line: Paragraph) and the gap unit (Full Line: a run of empty lines).
3. Implement outer movement in shared code. Route Line and Full Line `u` `o` through it, and delete their overrides. Behaviour is unchanged and the tests stay green.
4. Decide Char (MC).
5. When dynamic scopes exist (scope U2), the parent unit follows the scope, and iter-based `u` `o` gain outer movement.
6. Update the docs: roles instead of "flexible".
7. Feed roles into verb-target's `pick`.

## 12. Decision log and open questions

### Decisions

| # | Decision | Status |
|---|---|---|
| M1 | Modes supply data (unit split, parent unit, default scope). Movement behaviour is shared code | Proposed |
| M2 | A movement is accepted when one shared rule derives it | Proposed |
| M3 | Proposals are checked against P1–P7. Frequency breaks ties | Proposed |
| M4 | Outer movement is a movement role | Proposed |
| M5 | Fine/Coarse stays wherever a mode's units split into meaningful and insignificant | Proposed |
| M6 | R2: where `u` `o` would duplicate another pair, they carry outer movement | Proposed |

### Open questions

| # | Question | Recommendation |
|---|---|---|
| MA | R2, R1 or R3? | R2. Prototype R1 for comparison |
| MB | Keys for outer movement in modes without a duplicate pair (Word, Syntax Node) | Later. Shifted `u` `o` have no binding in `keymap.rs` today; a scope key is the other candidate |
| MC | Char `u` `o` | Try R2's result (first char of the previous/next subword). If the first non-whitespace char is missed, that's coarse Extremes, which needs its own role decision |
| MD | Parent unit for iter-based modes with no scope set | None: `u` `o` stay as they are until dynamic scopes exist |
| ME | Line's parent: paragraph, or indentation block (WJH's parent lines)? | Paragraph for `u` `o`, which keeps today's behaviour. The indentation block can come later as another ladder |
| MF | Is "duplicate pair" placement a rule or an exception? | Owner decides; argued in §10 |
| MG | Syntax Node `^` `v` (parent/child) versus P3 | Keep it. Tree depth is that mode's vertical. Revisit with Directory mode ([scope U11](../scope/exploration-units.md#8-open-questions)) |
