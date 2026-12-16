---
name: test-list
description: Make or amend a unit's test list. From the claim and what the dialogue settled, one item for each expectation, in an order of small steps, checked, and shown to the human for approval. Use after a unit's dialogue and before its brief is written, and whenever the list is to be amended.
---

# test-list — from a claim to a list of tests

*It is called by the `tdd-forward` skill between the dialogue and the brief, "Call the Skill tool with
\"test-list\"", and again whenever the list is amended. Among its sources is Kent Beck's "Test-Driven
Development: By Example". Its words are those of `README.md`: the test list, an item, the fake, the keeper.*

**What this is for.** The test list is where the human settles what the system should do. Both writers work
from it, one item at a time, and neither is sent it whole, so an error in it passes both. This skill is the
one procedure by which the list is made, ordered, checked and amended, so that it is made the same way in every
unit. The session proposes and the human decides. No writer runs it.

## 1. What it starts from

- **The claim**: one sentence about the system, settled in the dialogue. It becomes the feature test's name.
- **The settled tree**: the lines of the project's diary that the unit's dialogue wrote, the line of what it
  assumed among them, and the facts they rest on, in the project's facts file.
- **The project's testing configuration**: where its tests are, the form of a test's name, its labels.
- **The tree as it stands**: which of the operations the claim needs exist already.

The skill decides nothing that the dialogue left open. A path not followed to its leaf, or a question it meets on
the way, goes back to the dialogue as a branch, one question, before the list goes on.

## 2. The expectations

Put Beck's question to the claim: what set of tests, when passed, will show that the code does what the claim
says? Draw the answers from the settled tree, in this order:

1. each path the dialogue followed, to its leaf: the outcome there, which may or may not be a failure;
2. for each operation the unit adds, its empty case, the variant that does nothing.

An expectation is one behaviour of the system, said in one sentence, that can be seen from outside. Two
behaviours in one sentence are two expectations. It says what and never how.

**Each expectation names where it was settled**: the diary's line, by its date and its question's number, or
the fact. One that the session adds and no settled decision carries is marked "the
session's". It is put to the human with the list, who accepts it, and it is then recorded, or strikes it.

**What the change must not break** is not an expectation of the list. It is named in the bounds, with the
tests that already guard it; the test writer runs what stands at the head of each of its turns.

## 3. The items

One item for each expectation, in the brief's form:

```
N. **<the expectation, in a few words>.** <the expectation>
   - → "<the test's sentence>", `<file>`, <the project's label>
   - The fake it rules out: <the fake, and what shows it>
```

- **The sentence** will be the test's name, in the form the testing configuration gives. It states the claim
  and not its absence.
- **The file** is a path from the repository's root, whole on one line, under a path the configuration declares
  for tests.
- **The label** is the project's, where its configuration names one.
- **The fake** is the dumbest code that would pass this test, named where one is plausible, so that the test
  is written to rule it out. It is asked now, before any code exists, the one moment an implementation cannot
  answer for it.
- **A run by hand**, where no test can reach the expectation: the item says so and carries no sentence, so no
  cycle is asked of it, and the gap is named in the bounds. It gives the human the commands, the lines to expect,
  and names as one a run that is meant to fail.

## 4. The order

The items are numbered, and the cycles run in that order. It is set here, before the work.

1. **The first item is the smallest**: a case that does nothing, or one whose input and output are trivially
   easy to find.
2. **Each item after it is one step** from what will stand when the items before it are green: it teaches
   something, and it can be passed with confidence.
3. **Where an item is not one step**, a smaller item that is progress toward it is put before it.
4. **From the known to the unknown**: what the sources and the code that stands make certain comes first, and
   what the work is expected to teach comes later.

The order is of the cycles, not of the tests when they run: no item may need another item's test to have run.

## 5. The checks

Before the list is shown:

- an item whose mechanism another item already gives is folded into it;
- a decision that no behaviour can show has no item and stays in the bounds;
- no item says how: no test's body, no code, no name the bounds do not decide;
- every item names where it was settled, or is marked the session's;
- an item whose sentence holds two behaviours is two items, as section 2 has it, so that each is seen to fail;
- every expectation of section 2 has an item, a run by hand, or a line under "left out", below;
- **the size**: where the items fall into groups that could each carry a claim of its own, the session proposes
  to split the unit, one claim each. No number decides it.

The brief's other checks are `method.md` A5's and are made when the brief is written.

## 6. What the human is shown

One message, then a wait:

1. the claim;
2. the list, each item in the brief's form, and beside it where it was settled;
3. **left out**: what was considered and not listed, a line each with its reason: it belongs to another unit;
   it is code the unit does not write, trusted unless there is a reason not to; no behaviour can show it;
   or it is judged not worth a test, which is the human's to overrule;
4. the items that are the session's own, marked;
5. a split, if one is proposed;
6. where the unit removes or reshapes a door, the tests that stand and read it, a line each with what happens
   to it and at which step. There are three fates. Replaced by an item's test, and removed in that item's red.
   Kept, its claim and its name standing and its body changed, in the feature test's red, so that it passes both
   as the code stands and once the items are green. Or, where no body passes on both sides of one item's green,
   kept and changed in that item's red: it fails there with the item's test, for the item's reason, and passes
   at its green. An item whose red changes tests that stand comes after the items it would otherwise break. It
   is the bounds' part, and the human approves it with the list.

The human approves, changes or strikes. Then the brief is written from the template, the claim, the list and
the bounds, and what the human accepted of the session's own is recorded in a line of the diary. Nothing is
built, and no writer is sent a step, before the approval.

## 7. Amending the list

After `setup` the brief's text is never edited. The human appends a dated line and commits it, and this skill
drafts that line for them. It is called when a writer answers returned on an item, when the human returns a
red at the checkpoint, when the gate finds an expectation the list missed, and when the work shows a test the
list lacks.

- **The same rules**: sections 2 to 5 hold for an item changed or added, and its source is the human's word of
  that day.
- **An item too big** is changed to its smallest part, which is taken again now, and the rest is added as new
  items.
- **An added item** takes the next number, and its cycle comes after the list's.
- **A struck item** is struck by the amendment's words and stays in the text above.
- **A change that cannot be red** has no item and no step of the loop: the keeper closes no step outside a
  cycle. It is named in the bounds, and the human does it by hand between units (`method.md` A5.1).

The line's form is `Amended <date>: <what changes, and why>`.

## 8. What not to do

- Never decide what the dialogue left open, and never ask the human for a fact.
- Never write an item that no settled decision carries without marking it the session's.
- Never write how a test is made or how the code is to pass it.
- Never give the list to a writer; a writer is sent its one item.
- Never reorder the items after `setup`, and never edit the brief's text; the human appends and commits.
- Never let a number decide the size of a list.
