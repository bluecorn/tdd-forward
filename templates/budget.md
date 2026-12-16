# <the unit, in words>

<!-- the brief: written by the human, with the coordinator's help, before the work, from the settled tree of the
     dialogue and the test list made by the skill `test-list`; left uncommitted on the main branch, under
     harness/project/budget/, and committed alone by `setup` as the unit branch's first commit; its text is never
     edited afterwards, only amended by dated lines the human appends and commits. An item is the expectation, the
     quoted sentence after the arrow and the file in backticks after it; the file is a path from the repository's
     root, whole on one line. The Claim line has the same form, the sentence and the feature test's file. The
     sentence is the test's name, in the form the testing configuration gives: it is by that name that the code
     writer is sent the test and finds it in its own run. A run by hand carries no quoted sentence, so no cycle is
     asked of it. An item names the fake it rules out where one is plausible. A label after the file is the
     project's vocabulary, its configuration's. An item whose mechanism another item gives is folded before
     `setup`. The record of the work is not in this file: it is the branch's log,
     `git log --oneline <main>..unit/<stem>`, one line per step.
     The form is for the human who approves it: the three parts as headings, each item's sentence and its fake
     on lines of their own, the bounds as headed lists. The headings under Bounds are the parts every brief
     has; a unit adds one for each thing its dialogue decided, and leaves out one it has nothing for. Nothing
     reads the form: the keeper reads no budget document, and a writer is sent the bounds by their line range. -->

## Claim

"<one sentence about the system, the feature test's name>", `<file>`

## Test list

1. **<the expectation, in a few words>.** <the expectation>
   - → "<the test's sentence>", `<file>`
   - The fake it rules out: <the fake, and what shows it; more than one where more are plausible>
2. **<the expectation, in a few words>.** <the expectation>
   - → "<the sentence>", `<file>`, <the project's label>
   - The fake it rules out: <the fake, and what shows it>
3. **<the expectation, in a few words>.** <the expectation>
   - → <a run by hand, where no test can reach it, labeled so: the commands, the lines to expect, and a run that
     is meant to fail named as one>

## Bounds

### The parts

- **What stands**: <what of the product stands before this unit, and what the suite line runs at the test
  writer's first turn>
- **It may touch**: <each part, a path from the repository's root>
- **Untouched**: <every other file>
- **The test writer's**: <its files, and what is its in the feature test's red step: the stubs, and whatever
  the tests need in order to build>
- **The code writer's**: <its files>

### What the writers read

- **First**: the tree as it stands, and of it `harness/project/testing/configuration.md`,
  `harness/project/context/structure.md` and, where the project has it, `harness/project/context/guidelines.md`.
- **Of the dependency**: <what it may read, within the project's may-read: these files and no other>
- **The dependency's own tests**: <by path; a path they test is an item, or a gap named under "Known and
  untested">
- **Of the facts**, the project's facts file: <by their numbers>
- **Not read**: <by name>

### The names and places decided

<nothing an item does not reach; a heading of its own for each thing the dialogue decided, with the question it
was settled at>

### Left to the writers

- <what the brief does not decide, and whose it is to declare; each noted in its done where it was unclear>

### The tests

- <every support file the new tests rely on>
- <every reader of a door removed or reshaped, the comments that state its behaviour among them, and what
  happens to each test that reads it>
- <a program no test runs, where the unit has one: its file and what it holds, the code writer's at the last
  step>

### Known and untested, by name

- <what no test of this unit reaches>

### The switches

- the checkpoint <on or off>
- <what is run by hand before the gate>

Amended <date>: <what changes, and why; an item added takes the next number of the test list>

---

<!-- the acceptance: the human, at the gate, after the whole diff and the log -->

Accepted <date> by <who>: <the mutation run's score and survivors where a tool exists; the repeated run's count
and failures where the configuration names one; the amendments; what was left; the cost in tokens>, or
returned: <why>
