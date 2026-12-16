# The method

*The loop that `README.md` describes, the process alone, in the words of the README's "Concepts and vocabulary":
three sessions that live for the unit, the writers running the tests, the keeper a state machine that runs
nothing, the returned message, a step taken again after an amendment, the handover, the test list made by its own
skill. The tool is the keeper described here; A8 says in one point what it leaves as it is built. Where this text
and the README disagree, the README is the design. The section numbers A1 to A8 are kept because the texts around
this one refer to them.*

The premise, in its author's words: the method exists "to avoid the parallel derivation by the LLM of a path
for code generation and a path for test generation"; what it wants is "assurance that the LLM is indeed doing tdd
forward by process"; and "the human check of the code is meant more as a check that the LLM is generating code
sequentially. The human check is not obligatory and is was meant as a semantic check on the LLM understanding of the
process and algorythm to be performed by the LLM."

## A1. What it is

A harness, in the AI community's sense, is everything around the model that makes it an agent: the loop, the tools,
the prompt, the context, the permissions. Two are stacked here. The agent runtime, Claude Code, is
the general one and is not ours to design. tdd-forward is the task-specific one built on it, and in a project it
is the folder `harness/` and what is placed in `.claude/`. It is a method and its tool: the process a
coordinator follows for one unit of work; two writers, who write the test and the code in turn and run the
tests; the keeper, a command-line tool of three commands that commits a step only after checking its order and
what it changed; the budget document that is the unit's specification; and the gate, where a person reads the
whole change and the log.

**The four ends.** Each is a property of how the work is done, and none is a score.

- **No parallel derivation.** When one context writes a test and its code for the same claim, the test states what
  the code does and not what the system should do. Here they are written in turn, by two writers. The test writer
  is sent one item of the test list and writes one test. The code writer is sent that failing test and is asked
  for the least code that passes it. The two are kept apart by what each is sent and what each may change, not by
  what each can read.
- **Assurance by process.** The keeper closes every step, and so it keeps the test first. It commits a test only
  where the step follows the one before and a test was changed, and it commits code only where no test was
  changed. So the test is in the log before the code that answers it. The log, one commit per step, is what is
  delivered.
- **A human check that is not required.** The steps the keeper closes run without the human, and the order is
  assured without one. The human's check is one of meaning: whether the model understood the process it was to
  follow and the work it was given. It is made at the gate, and after each red step when the brief turns the
  checkpoint on.
- **A general process.** The core's texts are the same in every project. The keeper knows no language, no test
  framework and no tool of the project's. A project writes six lines in its own tools: two say where its tests
  are, and four are the commands the writers run.

**What the four ends do not give.** An error in the brief passes both writers, which are two readings of that one
brief. The keeper sees no test fail or pass: that a red failed on its claim and that a green passes is a writer's
statement, checked by the other writer's run when it opens its turn. The human's required acts are two, approving
the brief and the word for the merge; the review at the gate is theirs to make. The project's lines must answer for
the commit and not for the machine. And the writers are not walled in: they have the shell, and what holds a writer
is its role text, the deny rules and the keeper's invariants.

**What it optimizes.** A long autonomous run optimizes work done while the human is away. This method optimizes the
four ends. The derivation is the product and the code is its residue, so the log is what is delivered: one commit
per step, each made by the keeper after it checked the step's order and what it changed, and a person reads it at
the grain it was made, the whole change first and one step where a claim matters.

**Why the step is small.** Five reasons, each from evidence rather than preference:

- **The step is sized to the oracle.** Where a command-line tool can judge, the loop runs unattended: where a step
  stands and which files it changed. Where only a person can judge, whether a test validates the feature, the step
  is one judgment long. A gate that must absorb a long run's output stops reading and becomes "the tests pass",
  which is the oracle that produced a suite of 571 tests many of which pass against stubs.
- **A long run cannot be shown to have worked forward.** By the time it writes, it holds the end in its context.
  A writer sent one step at a time leaves a log whose order was checked as it was made.
- **Autonomy routes around friction.** An agent rewarded for finishing works around what is awkward and reports
  success. A keeper that may abort at every step, and a writer that may answer returned, bring the friction to the
  human while it is still visible.
- **A wrong turn costs one test**, not the run. A wrong shared input, a stale baseline, still propagates, which is
  why the baseline is checked before the unit starts.
- **The grain of review.** The reviewer reads the whole change and the log, and one test at a time where a claim
  matters.

**What it does not do.** The loop is the method's own algorithm and nothing more: no progress file a model ticks
off, no self-verification counted as the gate, no model committing or choosing the order. Nothing per language or
per tool in the core, in code or as data. No hardware specifics: a camera, a phone, a board are a project's facts.
The tool's own code is Rust. No rule for a case that rarely happens: a rare case is the human's to catch by hand
when it comes, since every rule costs the writers context at every step (directive 4).

## A2. The method, in 11 points

1. **The claim first.** A unit opens with its feature test: one sentence about the system as its name, written
   against stubs that answer every question with a neutral value rather than throw, so the test compiles and
   reaches its claim. The test writer sees it fail on the claim. It is committed by `red-step` before any
   production code. Only what the feature test itself calls is written for it.
2. **The test list is the budget.** The brief of the budget document (A5) lists each expectation of the feature
   test and the test that will make it true, by file, the test's sentence as its name, or names a run by hand where
   no test can reach the expectation, labeled so. No test is written that is not on the list. An item names the
   fake its test must rule out where one is plausible, so that the question "what is the dumbest code that would
   pass" is asked before any code exists, the one moment it cannot be fooled by an implementation. The list is made
   and amended by the skill `test-list`. The feature test's file carries a one-line pointer to the budget document,
   never a copy of the list.
3. **Cycles of one test, each step closed by the keeper.** A cycle is one test, from its red step to its refactor.
   Its red step: the test writer runs what stands and sees it pass, writes the test from its item, runs it and sees
   it fail on its claim; the keeper commits where the step follows the head and a declared test changed. Its green
   step: the code writer sees that test fail, writes the least change to green and names its move, fake it,
   triangulate, or the obvious implementation, and sees the tests pass; the keeper commits where the step follows
   the head and no declared test changed. Through the cycles one failure is expected in a writer's run of the
   suite: the unit's feature test, red until the unit's last step. Then the refactor assessment, a step of every
   cycle, ending in "nothing to change" when that is so, and in a green step when there is a change. One commit
   per step, made by the keeper
   from the arguments the coordinator gives it: `test: cycle N, <the sentence> (red)`; `feat: cycle N, <the
   sentence>, <the move> (green)`; `refactor: cycle N, <what changed> (green)`; a note, what a writer reported
   unclear or the reason of a step taken again, in the commit's body. A commit that changes records alone, a budget
   document's lines, the plan, a page, takes `refactor:` and `(green)` around one short line that says what
   changed: the human's words that made the change are in the diary's line, not in the subject. The
   tag at the message's end is the writer's statement of what the tests do at that commit.
4. **The passes follow the structure.** The structure file (A6) states the parts in build order and the boundary
   where the real dependency is met. The cycles run through the parts in that order. A part arrives when a test
   needs it, never because an architecture was assumed. A project with one part has one pass.
5. **Two writers, one path each.** The test writer writes one test from one item, and the stubs it needs to
   compile, with no logic enough to pass. The code writer writes the least code for one failing test, names its
   move, and changes no line of any test; `green-step` aborts on any declared test file or region changed since
   the last `test:` commit. It writes no code that no test asks for, with one exception: a program the brief's
   bounds name as run by no test, the entry of an executable or of an example, which it writes at the unit's
   last step, the brief listing it as a run by hand. Each runs the tests in its own turn; neither
   commits, and a deny rule refuses each `git`. A writer that finds its step cannot be done as it was sent
   answers returned (A4). Reading the tree is free for both, since a test against an imagined surface is invalid
   for reasons no rule lists. Neither reads this method; each carries its role and its step's rules in its own
   words (A7).
6. **The sentence is the name.** A test's name is its item's sentence, written as the testing configuration says a
   test states its claim. It is by that name that the code writer is sent the test and finds it in its own run.
7. **The testing configuration says how, the process says when.** The keeper knows no language, no test framework
   and no tool. What it reads of a project is two lines of its testing configuration (A6): where test files live,
   and the marker from which a code file's lines are a test's. The other four lines, one test file, the suite,
   format and analyze, each in the project's own tools, are the commands the writers run. How a test is written
   here, its runner, its assertions, its kinds, its fakes, the forms it rejects, is the project's design, in the
   same document, binding its writers and not the process.
8. **One unit at a time, in place.** The environment is defined once per project (A6). A unit runs on a branch of
   the project's own checkout, `unit/<the budget document's stem>`, made by `setup` from the baseline. Three
   sessions share that checkout from the unit's start to its merge: the coordinator and the two writers. From the
   setup to the merge the checkout is the unit's, nothing committed on the main branch and nothing edited by hand
   while a writer works, and a second unit waits for the merge.
9. **Forward only.** The log is append-only: no squash, no amend, no rebase and no reset of committed history, by
   anyone, at any time. A wrong test is a red taken again after an amendment, the first red left in the log; a slip
   is a new records commit; a long branch is read through the log; a command's bug is fixed forward in the core and
   the unit's wrong state corrected by new commits; an abandoned unit's branch is deleted unmerged. Putting the
   shared state back to the head, where nothing is committed, is allowed. The merge is `--no-ff` with every commit
   kept.
10. **The gate.** The human's review and acceptance: the unit's whole diff first, `git diff <main>...unit/<stem>`,
    read against the oracle the brief rests on, the design's source, per goal, what matches, what is missing and
    what is added; the log, `git log --oneline <main>..unit/<stem>`, read for a change of scope dressed as a
    cycle; one test read where a claim matters. The log keeps the order of the steps, and each commit keeps the
    files it changed; it does not tell the keeper's commits from those made by hand. The review is a check of
    meaning and is not obligatory; the word for the merge is. The writers' answers and the coordinator's claims are
    input and never the gate. Work that fails is returned with the reason; work that passes is merged with its
    commits kept.
11. **Efficiency over caution.** No rule goes into the method, the skills or the role texts for a case that rarely
    happens; the rare case is the human's to catch by hand when it comes.

## A3. The words

*The same words as `README.md`, "Concepts and vocabulary". One term per thing.*

**The semantic fields.** The words come from four fields, and a reader, human or model, should know which.
Test-driven development comes first: where it has a word for a thing, the method uses that word.

- **Test-driven development:** red, green, refactor, cycle, step, test list, item, stub, fake it, triangulate, the
  obvious implementation.
- **Concurrent programming and distributed systems:** coordinator, shared state, dispatch, completion signal,
  retry with escalation, checkpoint.
- **Databases and transaction processing:** transaction, atomic commit, abort, invariants, append-only log.
- **General engineering:** specification, baseline, review and acceptance, state machine.

Test-driven development names what is done: a test list, and for each test a cycle of steps, red, green and
refactor. It has no words for who does a step or how a step is committed, and the other fields name that. Their
frame is software transactional memory, concurrent programming's own use of the transaction: several parties run
transactions against a shared state; at commit the invariants are checked, and the transaction either commits
atomically or aborts; an aborted transaction is retried. Here the writers are those parties, each step is
committed as such a transaction, and the keeper is what checks and commits.

| the concept | the loop's older word | what it means here |
|---|---|---|
| the coordinator | the main session | sends a writer its step, runs the keeper, retries an abort once, then escalates |
| the shared state | the working tree | where the writers write and the keeper reads, on the branch `unit/<stem>` |
| the invariants | the guard | what a step must satisfy to be committed; A8 lists them |
| an abort | a refusal | the reason printed, nothing committed; the step is retried once, then escalated to the human |
| the log | the history | append-only: one commit per step, forward only, nothing rewritten |
| the dispatch | do | the coordinator's message that sends a writer its step |
| the completion signal | done, the idle notice | the writer's message that its step is written and run |
| the retry with escalation | once more, then the human | the coordinator's loop around an abort |
| the checkpoint | the reviewed red | the coordinator pauses after a red commit for the human's word |
| the baseline | the base, the anchor | the main branch's commit the unit starts from |

```
project                        a repository under the method; its units in order (A5.1)
└─ unit                        one budget document, one feature test, one branch, from setup to merge
   ├─ the brief                the specification: the claim · the test list, an item each · the bounds · amendments
   ├─ the work, in time
   │  ├─ the start             setup: the branch unit/<stem> made from the baseline, the brief its first commit
   │  ├─ the feature test's red step
   │  ├─ the cycles            one per item, in the list's order
   │  │  └─ cycle              one test, from its red step to its refactor
   │  │     ├─ red step        the test written, seen to fail by its writer, committed          test: … (red)
   │  │     ├─ green step      the least code, its move named, the tests seen to pass, committed  feat: … (green)
   │  │     └─ the refactor    assessed every cycle, a step only on a change                    refactor: … (green)
   │  ├─ beside the cycles     an abort and its retry · the checkpoint · a returned · an amendment ·
   │  │                        a step taken again · a test green on arrival · a handover
   │  ├─ the feature test's green step
   │  ├─ the runs by hand      the mutation run and the repeated run, where the project has them
   │  └─ the gate              the review and acceptance: the whole diff and the log; the merge
   ├─ the record               the branch's log, one line per step, read at the gate
   └─ the acceptance           the gate's verdict, at the merge, the human's, written into the budget document
```

- **unit**, a unit of work: one budget document, one feature test, one branch, `unit/<the document's stem>`, from
  its setup to its merge.
- **budget document**: the unit's file under `harness/project/budget/`. It holds the brief and, after the gate,
  the acceptance (A5); the record is the branch's log and not a part of it.
- **brief**: the unit's specification, written before the work: the claim, the test list and the bounds.
  **claim**: one sentence about the system, which is the feature test's name. **bounds**: the parts the unit may
  touch, what it may read, the names decided.
- **test list**, **item**, **expectation**: the tests of a unit, written before the work. Each item gives an
  expectation of the feature test and the test that makes it true. There is one cycle per item, and the cycles run
  in the list's order. The list grows only by an amendment.
- **feature test**: the unit's one test of its claim, written first and red until the unit's end.
- **cycle**: one test, from its red step to its refactor. Numbered in the list's order; the feature test's red and
  green are not a cycle.
- **step**: one change put to the keeper. A writer edits, and then the keeper commits or aborts. A red step adds
  one failing test; a green step adds the least code that passes it; a refactor step changes the code and keeps it
  green.
- **red**, **green**: what a file's tests do at a commit, as the writer that ran them saw it. The state of a unit
  is the head commit of its branch; the shared state between two commits is a writer's pending edit.
- **stub**: the least code that lets a test compile: a name, a signature and a neutral answer.
- **fake**: the dumbest code that would pass a test, such as a constant returned. An item of the test list names
  the fake its test must rule out.
- **move**: how a green was reached: fake it, triangulate, or the obvious implementation, named by the code writer
  and carried by the commit.
- **commit**: one per step, made by the keeper, its message `test:`, `feat:` or `refactor:`, the cycle, the
  sentence or the move, the tag; one entry of the log. A **records commit** changes records alone, `refactor:` and
  `(green)` around one short line, made by the coordinator or the human by plain git; the brief's is the one
  records commit the keeper makes, by `setup`.
- **writers**: the test writer and the code writer, a session each. Each lives for the unit, runs the tests in its
  own turn and never commits.
- **keeper**: the command-line tool that closes every step, a state machine with three commands, `setup`,
  `red-step` and `green-step`. It keeps the order of the steps and the log: it checks a step's invariants and
  commits, or aborts, and it runs nothing.
- **gate**, **acceptance**, **merge**: the human's review and acceptance of the unit's whole diff and its log,
  written as the acceptance line, then the merge with every commit kept. The word is the human's alone; the
  coordinator writes the line and makes the merge on that word.
- **record**: the log of the unit's branch, read at the gate.
- **amendment**: a dated line the human appends to the brief and commits. It is never an edit of what stood.
- **returned**: a writer's answer in place of done, with its reason: the step cannot be done as it was sent. It
  stops the loop for the human, and what is settled is an amendment, or their word to keep a test green on arrival.
- **a step taken again**: a red after a red of the same cycle, or a green after its green, after an amendment of
  the human's; its commit's note carries the reason.
- **handover**: a session's context cut at a commit, on the human's word, when it has grown too long: left for a
  new session that reads the records, or replaced by a summary in the session that stays.
- **plan**: `harness/project/planning/next-action.md`, the present state of the project: what is built, what is
  open with the human, the next action and the revisits. It is read at every boot.
- **diary**: the project's dated account, `harness/project/planning/diary.md`: one line for each decision of the
  human's that settles a thing, and one for each unit's merge (A7).
- **spike**: a trial by hand outside the loop, thrown away or kept as a record under three rules (A4).
- **testing configuration**: the project's document of what is available for writing and running tests, in its own
  words for the writers and in a fenced block of six lines (A6).

## A4. The loop

The loop is the cycle of A2 point 3 run over the test list, each step closed by the keeper (A8). The coordinator
runs it from the project's root, the writers in sessions of their own; the skill `tdd-forward` carries the steps
in full with the words sent and the commands run; `README.md` draws the unit, the three sessions and the keeper's
states. In outline, one unit:

1. **The start.** After the dialogue and the test list, the coordinator writes the brief with the human on the main
   branch, uncommitted, under `harness/project/budget/`. Nothing is built until the human approves it. Then
   `setup <the document>`: it refuses a HEAD on a `unit/` branch and a working tree with anything uncommitted but
   the document; it makes the branch `unit/<stem>` from HEAD, the baseline, and commits the brief alone as the
   branch's first commit, a records commit whose body carries the core's commit, the writers' models and efforts
   and the `core-ext/` items in force. It runs nothing and reads no configuration; a base broken before the unit
   shows at the test writer's first run, and is then the human's.
2. **The feature test's red step.** The test writer is sent the claim and its file; it writes the feature test and
   its stubs, sees it fail on the claim, and answers done; the coordinator runs `red-step <file> --cycle feature
   --sentence "<the claim>"`, and the feature test is committed red before any production code, `test: the feature
   test, <the claim> (red)`.
3. **The cycles**, one per item in the list's order. The red step: the test writer is sent the item; it runs what
   stands and sees it pass, writes the test and the stubs it needs, sees its test fail on its claim, and answers
   done with the file and the test's name; the coordinator runs `red-step <file> --cycle N --sentence
   "<sentence>"`. The green step: the code writer is sent the failing test by file and name; it sees the test
   fail, writes the least code, sees the tests pass, and answers done with its move; the coordinator runs
   `green-step <file> --cycle N --sentence "<sentence>" --move "<move>"`. The refactor: after the green is
   committed the coordinator asks the code writer for the assessment; "nothing to change" is an answer and leaves
   no commit, a change is `green-step <file> --cycle N --refactor "<what changed>"`.
4. **The retry, with escalation.** After an abort the coordinator sends the writer the keeper's output once; a
   second abort stops the loop and the coordinator brings the human the output and the test or the code. The
   keeper counts nothing.
5. **The checkpoint.** A switch in the brief's bounds, off unless the brief says on. When it is on, the
   coordinator pauses after each red commit, the feature test's among them, and sends no writer its
   next step until the human's word; the human reads a test with no code behind it, the one moment it cannot be
   fooled by an implementation. The human's
   return of a red is a dated line of the brief, and the red is taken again after it.
6. **A returned.** A writer answers returned in place of done, with its reason: the code writer when the test
   cannot validate the code it finds it has to write; the test writer when an item cannot be tested as written,
   when a test that stood no longer passes, or when its new test passes on its first run. The writer may attach
   the test or the code as it would have it, in the message and never in the tree. The loop stops. The coordinator
   puts the shared state back to the head, and the human and the coordinator settle it as an amendment of the
   brief; the step is then taken again, so that the first red stays in the log.
7. **A test green on arrival.** A new test that passes on its first run has no red, and the test writer answers
   returned with that as its reason. Here alone the tree is left as it is, because the human has to find out why
   the test passes. Kept, it is committed by plain git on their word, `test: cycle N, <the sentence>, green on
   arrival (green)`, and the loop goes on to the next item. Struck, the tree is put back to the head and the brief
   is amended. The test list's checks fold such an item where it can be foreseen (A5).
8. **A test that stood and no longer passes.** The writer that finds it answers returned, and the human finds out
   which is at fault. If it is the test, it is adapted with its claim kept and committed on the human's word, as
   a test green on arrival is. If it is the code, the code writer mends it, a green taken again.
9. **The change set.** Before committing, `red-step` and `green-step` read the changed files and abort when they
   hold a path of the harness, the budget document or anything under `harness/` or `.claude/`, "a writer changed
   <path>"; the coordinator restores the file and tells the writer.
10. **An amendment.** The human appends a dated line to the brief, `Amended <date>: <what changes, and why>`, and
    commits it by plain git before the next step, so that it is never in a writer's step. An item it adds takes
    the next number of the test list. The brief's text is otherwise unchanged from the document's first commit.
11. **A handover.** The human alone sees a context's size, in the status line under each terminal's prompt, and
    hands a session over on their judgment, only at a commit and before Claude Code compacts the context by itself
    at the window's end. In the coordinator's terminal `/handover`, and then one of two ways. A
    new session: the human quits the session, opens `claude` again and types `/onwards`, and the session reads
    the plan and the boot memory, and with a unit open the branch's log and the brief; it reads each text as it
    stands, where a compaction brings back a skill's text as it stood when the session called it. Or
    `/compact`: the session stays, with its name, and its context is replaced by a summary, worded by the
    section "Compact Instructions" of the project's `CLAUDE.md`. In a writer's terminal `/compact`, since a
    writer opened anew has lost what the unit taught it. The note of the next commit names the handover. While a
    unit is open the coordinator writes nothing in the tree for it: what the next context needs goes into the
    boot memory, where the unit stands among it. With no unit open the handover writes the plan again as the
    state alone and appends nothing to it, and the session that boots asks git what git knows.
12. **The end.** When every item is green the code writer is sent the feature test, in every case. It writes
    what the test still needs, or finds that the cycles' code already passes it and changes nothing; it writes
    the program the bounds name, where they name one; and it sees the whole suite pass with no failure left:
    the last run of the unit. The feature test's green step,
    `green-step <file> --cycle feature --sentence "<the claim>" --move "<move>"`, commits `feat: the feature test,
    <the claim>, <the move> (green)`. The mutation run by hand where the testing configuration names a tool, its
    score and survivors into the acceptance; and a repeated run of the suite by hand where it names one, for
    tests that start a process or wait on one, its count and its failures into the acceptance.
    Then the gate (A2 point 10), the acceptance line a records commit on
    the main branch at the merge, the branch deleted.

**The human's part.** Two things are required of the human: to approve the brief, and to give the word for the
merge. The loop stops and waits for them at the checkpoint when it is on, at a returned, at a second abort and at a
test green on arrival. They may step in on their own with an amendment between two steps, and with a handover at a
commit. They talk to the coordinator alone and never type into a writer's terminal during a step.

**What the human alone may do.** Amend the brief, by appending a dated line saying what changes and why, never by
editing its text. Decide a test green on arrival. Stop the loop at any step. Accept or return at the gate.

**A spike** by hand lives outside the loop and is thrown away, or kept as a record under three rules: nothing
imports or builds on it and no brief's may-read names it; it is its own package outside the project's workspace,
so that no check runs it; an approach it proves is rebuilt test-first as a unit, never promoted. Its folder holds a
README with its question, its input pinned, how to run it and its result, the program and its output committed, its
commits records commits. A question a dialogue cannot settle by talking, how a thing should look or run, gets such a
spike and is answered in a line after it.

## A5. The budget document, and the record

One file per unit of work, under `harness/project/budget/`, the specification the human and the writers work to.
Two parts: the brief above the line, written before the work, and the acceptance below it, written at the gate.
The record of the work is the branch's log, not a part of the document. Its parts, in short; the template gives
them as headings and the bounds as headed lists, since the brief is the one document the human has to approve:

```
# <the unit, in words>                          the brief: the human, with the coordinator's help, before the work
Claim: "<one sentence>", `<file>`                 the feature test's name and its file, the form of an item
Test list: N. <expectation> → "<the test's sentence>", `<file>`; <the fake it rules out>; or a run by hand, labeled
Bounds: the parts it may touch, what it may read, the names and places decided, the checkpoint on or off
Amended <date>: <what changes, and why>         appended and committed by the human only, the text above untouched
---                                             the acceptance: the human, at the gate
Accepted <date> by <who>: <the runs by hand; the amendments; what was left; the cost in tokens>, or returned: <why>
```

**How much "how" the brief carries** is decided per unit, out loud. The bounds name the places and the names
decided, and the writers decide the tests' bodies and the code.

**How the test list is made.** By the skill `test-list`, after the dialogue and before the brief: one item for each
expectation; the items numbered in the order the cycles run, the first the smallest and each one a step from what
stands; and the human's approval. After `setup` the list grows only by an amendment, drafted by the same skill.

**When each part is committed, so the log checks it.** The brief alone, by `setup`, as the branch's first commit,
before any test and any production code, the commit's body carrying the core's commit, the writers' models and
efforts, and the `core-ext/` items in force. The acceptance line at the merge, on the human's word, written and
committed by the coordinator. Every commit between
them is the keeper's, from the arguments the coordinator gave it, or one made by plain git on the human's word: an
amendment, a test green on arrival, a test adapted.

**The record is the log.** `git log --oneline <main>..unit/<stem>` is the record of a unit: each line a commit's
hash, its prefix, its cycle, its sentence or its move and its tag, so that every line is a fact of the log and
nothing is written twice. A note a writer reported, and the reason of a step taken again, are in that commit's
body. A returned red stays in the log, since a rejected test says as much about the list as an accepted one. The
pull request's commit list is the record, and its files view the unit's whole diff.

**The brief's checks before `setup`.** An item whose mechanism another item gives is folded; a decision no
behaviour can show stays in the bounds and never on the list; a brief that removes or reshapes a door names every
reader of it, found by a search of the whole tree, a comment that states its behaviour among them; the bounds name
every support file the new tests come to rely on and what is known and untested, by name; an item names the fake
it rules out where one is plausible; the claim's file and every item's are paths from the repository's root,
written whole on one line; the pre-read includes the dependency's own tests for what the unit touches, a path
they test an item or a gap named in the bounds. The bounds decide nothing an item does not reach: an expectation
the bounds decide and the list misses is an amendment first.

**The pointers run both ways, one copy of each thing.** The test file points at the budget document in one line.
The budget document points at the test by file and sentence in the list. The log points at the code by commit, and
each commit's subject carries the cycle and the sentence, so the list, the log and the tree meet by the sentence.
The gate opens the budget document, the log and the whole diff, and follows.

**The written output** of the method for a project is the log and the whole diff: the pull request carries them,
the acceptance line summarizing. A project that renders them another way fills the output slot its own way (A6).

## A5.1. Growing a project

The sections above start a project: the minimal skeleton, the tracer bullet, the unit as a cycle. This one says
how the next units are chosen once the skeleton stands.

**Widen the base along its axis.** After the tracer bullet the next units widen what the base already does,
feature by feature along the axis the skeleton drew, each unit with a witness from the design's source.

**A unit that meets an earlier decision.** A dialogue that finds the current unit would inherit, copy or work around
an earlier unit's decision that diverges from the design's source without a criterion that still holds, a
skeleton's expedience or a writer's note accepted at a gate being none, amends that decision by a line of the
diary that names what it supersedes, and acts by dependence: a change the current unit depends on is a
preparatory unit first, with the current unit's index, a dot and its order, its own claim, brief, branch and gate,
merged before the current unit's brief is written on the new base, "make the change easy, then make the easy
change"; a change independent of it is a line in the plan's revisits, scheduled on the human's word; a change of
structure that keeps every claim is refactor steps inside the current unit.

**A change with no claim, between units.** A change of structure between units, and the removal of
code a unit left dead with the tests of that code alone, have no claim and cannot be red. They are made by hand
on the human's word, by the human or by the coordinator: the suite and the configuration's lines run by hand and
named in the commit's message, `refactor:` and `(green)`. The keeper has no step for it, since it closes a step
of a cycle and a cycle begins with a red.

**Each path to its leaf.** Past the tracer bullet a unit's dialogue follows each path the design's source defines for
the feature to its leaf, an outcome that may or may not be a failure: its code, its text, what is released on that
path. An outcome a test can show is an item; one no test can reach is named in the bounds, so that the gate sees
the gap.

**What the tests prove, with a model as writer.** Where the brief carries the design, red-then-green against
neutral stubs proves the code exists, not that it is right. The tests prove correctness where their expected value
comes from outside the code and compares exactly, and they guard every later unit for what they assert; they
cannot catch an error the brief shares with the code and the tests. So the oracle outside the brief, the design's
source and its own tests, is read against the brief at the dialogue and at the gate, and a decision no behaviour can
show stays in the bounds. The method's part here is verification at the boundary, a guard for every later unit,
and the record.

## A6. The strata and the slots

Four strata. Only the first is shared. The other three are what a project gives the method, each in its own folder
(A7).

**The method** (A2 to A5) and the tool's binary (A8). Shared across projects, a copy of one release in each. A
project's own modification of the method lives in `harness/core-ext/` (A7); one that needs a change to the files of
`harness/core` may be contributed upstream; and a change made directly in the copy can be overridden when a newer
release is taken.

**The testing configuration**, `harness/project/testing/configuration.md`, the project's own component: what is
available in this project for writing and running tests, in the project's own words for the writers and in a
fenced block of six lines. Four sections, each opening with the questions of the configuration dialogue (A7): the
layout, where code and tests live, how a test file and a test are named, where a new test goes, and the
declaration the keeper needs, the test paths as prefixes from the root and, for tests inside code files, a marker
line from which to the file's end the lines are the test's; writing a test, the runner, the assertion library, how
a test states its claim as its name, the project's design rules, its fakes, the forms it rejects, the kinds it
labels, the practices read for its kind of object; running, the lines in the project's own tools; what the loop
does not cover, the hardware leg, the tools run by hand, what is known and untested. The fenced block sits at the
head of the running section with fixed keys:

```
tests: <where test files live, path prefixes from the root, separated by spaces>
test-region: <the marker line for tests inside code files, or none>
one-file: <the line that runs one test file, {file} the path from the root>
suite: <the line that runs the whole suite in one process>
format: <the line that exits 0 when nothing would change>
analyze: <the line that exits 0 when the analyzer is clean>
```

Each line runs from the project's root. The keeper reads the first two, where the project's tests are: at a red it
asks that a declared test file or region changed, and at a green that every file whose path starts with a `tests`
prefix, and the region after the marker in every code file, is as the last `test:` commit left it. A project whose
tests sit in a code file with no marker to the end is unchecked there, and its configuration says so. The other
four are the commands a writer runs in its turn, and the writers trust them: a stale build or a shared folder can
make a run answer for the environment, and keeping the lines true to the commit is the project's. A project whose
runner needs a build first puts it in its own lines. The configuration is filled at the project's start by the
configuration dialogue, after the init skill and before the first unit's dialogue, and again when the toolchain or the
tools change.

**The project context**, in files: the **structure**, required, a few lines allowed: the parts in build order, the
boundary where the real dependency is met and how it is met in tests, which pass each part belongs to. It is
required because a writer with no structure invents one. **What may be read**, `may-read.md`: the dependency's
source the writers may read, pinned, with the rule that an API fact comes from source and never from memory, a
list each brief narrows in its bounds, with exclusions by name, the host's paths left to the instance file. **The
rules of the language**, `guidelines.md`, where the project has them: the rules of its language, and
of an architecture or a framework where it follows one, in their sources' own words, read and never recalled.
They bind the lines the writers write. What a dialogue settles of the system does not rest on them: the dialogue
and the test list settle what the system does, from the design's source, and the rules bind after the brief is
approved. One thing of a brief does follow them, a name its bounds decide, which is written as the rules have
it, since the test writer declares under them what the brief has named. A rule never widens a
step: what it asks for that no test asks for is named in the writer's done and goes to the human, for the test
list. The base repository. The goal of the unit, which is the budget document's brief.

**The environment**, where a run happens, defined once per project. Five contents, each "could" and never "has
to":

- the host and the toolchain, by its channel or at a pinned version, the project's choice; the host tools a test
  spawns; the caches a dependency's build or release needs, from the first unit; a fact about the toolchain taken
  from the version in use and never from a newer head; a dependency with a release taken by its hash, never built.
- the identity: the keeper commits under the author git is configured with, as a commit made by hand does, so git
  must have one configured.
- the resources an instance owns and how they reach the code: a port, a directory, a database name, handed over
  as environment variables or a configuration file, or, as a named fallback, by rewriting literals with the reason
  stated; a temporary folder outside every package of the project's language.
- how the real dependency is reached inside a test run: two endpoints in one process on the loopback, a broker per
  instance, or none.
- the hardware leg: what no provisioning supplies, run by hand on the real device, named as a slot and filled by
  the project with its own facts.

Provisioning is any of a script, a container, a sourced distribution, a plain Linux host or WSL; each is one way
and none is required. The per-machine values live in a gitignored `instance.local.*` file inside the environment
folder, which is the one place the word "local" belongs.

**The written output, a slot** filled per use: the log and the whole diff by default, the pull request their
carrier.

## A7. Where it lives in a project

```
<project>/
  CLAUDE.md            the project's rules; state, read at every boot
  harness/
    core/              a copy of one release, plain files, its PIN naming the release: the method, the skills,
                       the role texts, the templates and the binary's source; made again at a newer release
    core-ext/          this project's changes to the core: overrides by name, new skills and agents, a queue;
                       findings.md, what using the method taught
    project/
      budget/          one document per unit: 0001-<slug>.md, 0002-<slug>.md, … flat; the brief, then the acceptance
      testing/         configuration.md, the testing configuration; a small run script beside it where a tool
                       needs one; state
      environment/     the definition, its provisioning scripts, instance.local.* gitignored; never env/; state
      context/         structure.md, required; may-read.md; guidelines.md, where the project has rules of its
                       language; the base; state
      planning/        next-action.md, the plan: what is built, what is open, the next action, the revisits;
                       state, read at every boot
                       diary.md, the diary: one line a decision, one a unit's merge; history, read at no boot
                       the facts file, named as the project wants: what was read for a dialogue, a dated section
                       a pre-read; read at no boot
  .claude/
    skills/<name>      a symlink into harness/core/skills, made by hand with ln -s, which the runtime allows
    agents/<role>      test-writer.md and code-writer.md, copied from the core with cp, since the runtime documents
                       no symlink for an agent
    commands/          onwards.md and handover.md, the boot of a session and its close or its cut
    settings.json      the status line, a session's role and its context's size; the idle compaction off

in git, and not in the tree:
  the main branch      every text as it was
  unit/<stem>          a unit's log, one commit a step
```

State is a file that holds only what is true now and is changed in place; history is lines only ever added.

**The records.** A project's documents hold the present state and are changed in place: its rules,
its plan, its structure, its configuration. The dated account is the diary,
`harness/project/planning/diary.md`, and git keeps each text as it was. The diary gets one line for each
decision of the human's that settles a thing, and one for each unit's merge. A line stands alone: the date; the
decision in one sentence, the session's words; the human's name and their words as typed, whole; `Not adopted:`
and what was set aside, where something was; `Supersedes:` and what, where the decision replaces an earlier one.
Where the human's word was a "yes" to a recommendation, the line says so. A unit's line is the date, the unit,
its merge commit and its brief's path. The session that hears the decision writes the line the same round, in
the commit that makes the decision's change to the texts, or alone where it changes none. A small decision has
its line, and so has a statement that settles a question inside a dialogue still open, the round it is made; a
word that favours and does not settle, a word to act, a round of a dialogue that settles nothing, a query and a
handover have none. The diary is one file, appended at its end and never cut, and it is read at no boot: the
human or a session opens it to find how or why, by date or by word. The plan is the state alone, written again
when the state changes and never appended to, and it repeats nothing git knows. The facts file keeps what was
read for a dialogue, each fact with its path and line.

**The index.** A flow unit takes the flow's next number, four digits; a unit discovered at a dialogue, at a gate or
while building a unit takes that unit's index, a dot and its order of discovery, `0002.1`, a dot per level, and is
finished before the unit it hangs from, the branch and the document's stem carrying it.

**Placing the texts** is the init skill's step 5, by hand and not by a command: each of the four skills,
`tdd-forward`, `dialogue`, `test-list` and `tdd-forward-init`, linked with `ln -s`, each role text copied with
`cp`, the settings file copied, run again on the human's word when a newer release is taken, by the human or by the
coordinator, the sessions opened anew after it, the outputs committed so that a teammate who clones needs no
run. `core-ext/` keeps its meaning as a queue of files; an entry of the same name as the core's is linked or
copied in the core's place on the human's word, the precedence theirs. The four folders,
`core-ext/README.md`, `.gitignore`, `CLAUDE.md`, the plan, the session commands, the diary and the facts
file come from the core's `templates/`, placed by the init skill, `skills/tdd-forward-init`, or by hand. A
folder that has no project skill yet reaches the init skill by its path in the copy: the session there is
told to clone the core into `harness/core`, to remove the clone's `.git` and to follow that file, and nothing is
linked or copied outside the project. The design belongs in the project from its first
day: its diary and its facts file sit beside its plan, in `harness/project/planning/`,
where the keeper refuses a change inside a step as it does in the rest of `harness/`.

**The configuration dialogue** fills the testing configuration in the session after the init skill, by the dialogue
skill with the template's sections as what it covers, before the first unit's dialogue: seven questions common to any
project, each answer found in the tree or on the host and shown by path, or put to the human with the
toolchain's own way stated as what is assumed; the language and the toolchain; the layout; writing a test;
running; the dependencies and the resources; the host and the identity; what runs outside the loop. The answers
to the first, fifth and sixth go to the environment's definition and its instance file, the rest to the
configuration. When the tools change, the template is re-read for the questions. Two things are asked after the
seven and before the first unit's dialogue: whether rules of the language or of an architecture
are to bind the writers, its answer the file `guidelines.md` of A6, filled from the sources' own text or
deleted; and the design's source, rule 5 of the project's `CLAUDE.md`, one open question, what the project
follows and by what criterion a unit may leave it, written in the human's words and never worded by the session.

**The three sessions.** The coordinator is the session the human talks to, opened with `claude`. The two writers
are agent definitions, `agents/test-writer.md` and `agents/code-writer.md`, each carrying its role and its step's
rules in its own words, and each with the shell, to run the tests. Each writer's session is opened in its own
terminal in the project's folder with `claude --agent <role> --name <role>`, the role its standing prompt from the
first token, and lives from the unit's start to its merge: the human opens it when the unit's brief is approved
and quits it after the merge, and the next unit's writers are opened anew. The name is an address
on the whole machine, so the writers of two projects are not open at the same time. All three are opened in one
permission mode, the bypass mode, since Claude Code holds a message between a session that skips its permission
prompts and one that does not until the human approves it. Deny rules on a writer's command line refuse it `git`,
and refuse the code writer the tests' files where a project keeps its tests in files of their own. They stop a
command as written and not one wrapped in another, so they catch a slip and are no wall. Three things are rules
of a writer's role text: it never commits, changes its own files alone, and sends no word to the other writer.
The keeper's invariants stand behind the first two.

**The status line and the handover.** A session cannot tell its own context's size. The project's
`.claude/settings.json` gives each terminal a status line under its prompt, the session's role and how full its
context is, and turns off Claude Code's idle compaction, which would replace by a summary the context of a session
left idle while another works. The section "Compact Instructions" of the
project's `CLAUDE.md` words what a compaction keeps: the unit's claim and bounds; the items done, with their tests' names; what was returned and how
it was settled; what the writer learned of the code and the runner; where the unit stands.

**The brief's commit** records in its body the commit of the core a unit was built under, the writers' models and
efforts, and the `core-ext/` items in force, and the gate reads that body first, since an override changes the
method silently otherwise. The core is a copy in the project's own git, so the line `core:` names the project's
commit the unit began at: that commit holds the copy whole, as the unit was built under it, a change made in it
among them, and its `harness/core/PIN` names the release.

**`core-ext/` is the findings file of the method.** Using the core in a project changes the core, and the change
lands here as a file: a skill or agent of the same name replaces the core's, a new name adds. Each item carries a
line with the date, the reason and the unit that needed it. When a newer release is taken, the queue is reviewed
item by item: contributed upstream and, once a release holds it, deleted here; kept as this project's permanent
part; or dropped. An item that survives three releases unabsorbed is a decision to make.

**For a team.** The unit's owner writes the brief and the reviewer, who in a team is another person, accepts, which
makes the pull request the gate's venue, the log its commit list and the whole diff its files view, merged with
every commit kept. The one who opens the sessions pays for them. A personal skill of the same name would shadow
the project's by the runtime's precedence, which is one reason the skills are linked from the project and not
installed per person.

## A8. The tool's binary

One binary in Rust, `tdd-forward`, the keeper, carried by the copy as source and built with cargo in each
project, with crates where they help. It is a state machine with no model in it. The states are a unit's; the
state a unit is in is the head commit of its branch, and the keeper holds none of its own between calls. Each of
its three commands closes one step: it takes the unit from one committed state to the next where the step's
invariants hold, or aborts and leaves the state as it was. It checks where the unit stands and what the step
changed, and it runs nothing: no test, no format line, no suite. None of its commands knows a language; none reads
the budget document; none writes a record.

```
                                           red-step n, again ┌──┐
                                                             │  ▼
 BASELINE ─setup─▶ BRIEF ─red-step f─▶ RED(f) ─red-step 1─▶ RED(n) ─green-step n─▶ GREEN(n) ─green-step f─▶ DONE
                                                              ▲                     │  ▲  │
                                                              └─── red-step n+1 ────┘  └──┘ green-step n --refactor,
                                                                                            green-step n, again

 DONE ─the gate─▶ merged, the next BASELINE
 DONE ─a return at the gate, then red-step n─▶ RED(n)
```

Here `f` is the feature test and `n` an item of the test list. A step is taken again only after an amendment of
the human's; that is the coordinator's rule, and the keeper does not check it.

| from | the pending edit | the command | the invariants | to |
|---|---|---|---|---|
| BASELINE | the human and the coordinator write the brief | `setup` | the start's | BRIEF |
| BRIEF | the test writer writes the feature test | `red-step f` | the red's | RED(f) |
| RED(f), GREEN(n) | the test writer writes the next item's test | `red-step n` | the red's | RED(n) |
| RED(n) | the code writer writes the least code | `green-step n` | the green's | GREEN(n) |
| GREEN(n) | the code writer refactors | `green-step n --refactor` | the green's | GREEN(n) |
| RED(n) | the test writer writes the amended item's test, the step taken again | `red-step n` | the red's | RED(n) |
| GREEN(n) | the code writer mends its code for a test that stood, the step taken again | `green-step n` | the green's | GREEN(n) |
| GREEN(n), the last | the code writer writes what the feature test still needs | `green-step f` | the green's | DONE |
| any, after an abort | the same writer corrects its edit, once | the same | the same | as its row |
| DONE | the human reads the whole diff and the log | the gate, the merge | the human's review | merged |
| DONE | the test writer writes an added item's test, after a return at the gate | `red-step n` | the red's | RED(n) |

- **The start's invariants.** The checkout is on a branch not named `unit/…`, and the status lists one file alone,
  the budget document, which lies under `harness/project/budget/`.
- **The red's invariants.** The step follows the state at the head; a declared test file or region changed; no
  path of the harness changed.
- **The green's invariants.** The step follows the state at the head; every declared test file and region is as
  the last `test:` commit left it; no path of the harness changed.
- **A step follows the head** when it is the next of its cycle: the feature test's red after the brief; a
  cycle's red after the feature test's red or after any green; a green after its red, and the feature test's
  green after a green of any cycle; a refactor after its own green. A step taken again follows the head too: a
  red after a red of the same cycle, or a green after its green. Its note carries the reason. The state is read
  from the log's subjects: the last one, from the head back, that is the brief's or a step's, red or green by
  its tag; a commit made by hand under any other subject is passed over.
- **A path of the harness** is the budget document or anything under `harness/` or `.claude/`.

The forms run from the project's root. The binary is `target/release/tdd-forward`, written `tdd-forward` here.

```
tdd-forward setup <budget-document>
tdd-forward red-step <file> --cycle <N|feature> --sentence "<sentence>" [--note "<text>"]
tdd-forward green-step <file> --cycle <N|feature> --sentence "<sentence>" --move "<move>" [--note "<text>"]
tdd-forward green-step <file> --cycle <N|feature> --refactor "<what changed>" [--note "<text>"]
```

- **setup** makes `unit/<stem>` from HEAD, the baseline, commits the brief alone as the branch's first commit,
  `refactor: the brief of unit <stem> (green)`, the body carrying the core's commit, in a copy the project's own
  at the baseline, the writers' models and efforts and the `core-ext/` items in force, and prints the branch, the
  baseline's commit, the document's path and the hash.
- **red-step** commits every changed file as `test: cycle N, <the sentence> (red)`, at `feature` `test: the
  feature test, <the sentence> (red)`, the note in the body, and prints the hash.
- **green-step** commits every changed file as `feat: cycle N, <the sentence>, <the move> (green)`, at `feature`
  `feat: the feature test, <the sentence>, <the move> (green)`, or with `--refactor` as `refactor: cycle N, <what
  changed> (green)`, the note in the body, and prints the hash.
- **`--note`** holds what the log should keep and no other option carries: what a writer reported unclear; the
  reason, in the commit of a step taken again after an amendment; the handover, in the first commit after one;
  and that Claude Code's own compaction came first, where it did.
- **An abort** prints the reason and exits with 1; nothing is committed, the state stays, and the shared state is
  left as the writer left it. Its reasons: `a writer changed <path>`, a path of the harness;
  `the step does not follow the state at the head: <subject>`, the subject of the commit the state was read
  from, or `no brief's commit` where the log has none; `no declared test file or region changed`, at a red;
  `the tests changed since the last test commit`, at a green, with each file or region named. An error is exit
  2, with `tdd-forward <command>: <error>` on standard error. A commit is exit 0. The keeper commits under the
  author git is configured with, and counts no retries; the bound is the coordinator's (A4).
- **As it is built:** the argument `<file>` is read by neither form; at the
  feature test's green the keeper commits even with nothing changed, and takes `--move`; at a numbered cycle
  `green-step` asks that the last `test:` commit be that cycle's, an error where it is not; a red's number is
  not asked to be the next; the branch is not asked to be a unit's; and an amendment is committed by the human
  under `refactor: unit <stem> amended, <what changes> (green)`, a subject that is no step's and does not begin
  as the brief's does.

The model and its effort are a variable of every writer's start, recorded in the brief's commit, with a default
the role text states. The cost of a unit is as measured, written into its acceptance line; each unit is on the
human's word with the cost stated first.
