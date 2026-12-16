---
name: tdd-forward
description: Build one unit of work test-first under the method, the loop run by the coordinator with two writers in sessions of their own that live for the unit and run the tests: the dialogue, the test list and the brief first, setup, a red step and a green step per item, the feature test's green step, the gate on the unit's whole diff and the log, the merge. Use for every unit of work in a project that takes tdd-forward.
---

# tdd-forward — a unit built by the loop

*The loop as `README.md` at the root of the core describes it: the writers' sessions live for the unit and run
the tests; a writer may answer returned; a step is taken again after an amendment; a session is handed over by
`/handover` and `/compact`; the test list is made by the skill `test-list`. The command forms below are the
keeper's: it runs nothing, and commits a step only where it follows the state at the head.*

**What this is for.** `method.md` at the root of the core is the method, and this file is what the coordinator
does with it, step by step, for one unit of work. The coordinator is the session the human talks to; Claude Code
calls it the main session. It settles the unit's design with the human in a dialogue, makes the test list and
writes the brief with them, runs `setup`, sends each writer its step and runs the keeper's command that closes
it, retries an aborted step once, brings the whole diff and the log to the gate, and never writes a test or code
itself. The writers' role texts are `agents/test-writer.md` and `agents/code-writer.md`; the keeper's commands
are `method.md` A8.

## 1. Before the work: the brief

1. **The baseline**: the main branch at the previous unit's accepted state, committed and clean. Never a working
   tree with uncommitted changes but the brief.
2. **The dialogue.** Call the Skill tool with "dialogue": the pre-read into the project's facts file, the opening,
   one question a round until every path is followed to its leaf, the settled tree as lines of the project's
   diary, a line a decision.
3. **The test list.** Call the Skill tool with "test-list": from the claim and the settled tree, one item for
   each expectation, ordered from the smallest, checked, and shown to the human, who approves, changes or strikes.
4. **The brief**, from `templates/budget.md`, written by the human with the coordinator's help, under
   `harness/project/budget/`: the claim in one sentence with the feature test's file, the test list, the bounds.
   Nothing of how: not the tests' bodies, not the code. Before `setup` the brief is checked (`method.md` A5): a
   brief that removes or reshapes a door names every reader of it, a comment that states its behaviour among
   them; the bounds name every support file the new tests rely on, what is known and untested, and whether the
   checkpoint is on; every file is a path from the repository's root on one line. What the bounds give a writer
   to read is named as a writer can read it: `git` is refused a writer, `git help` with it, so git's own words
   are named by the manual page, `man git-<command>`. The brief is left uncommitted on the main branch for
   `setup`. Nothing is built until the human approves it, and each unit starts on their word with the cost stated
   first. The cost is stated as it is spent: each request of a session reads its whole context, so a session
   costs its requests times its context's size, and the last unit's acceptance has the measure to state it from.
5. **The suite once**, by hand, the configuration's `suite` line from the root, when the coordinator chooses to;
   a base broken before the unit shows at the test writer's first run otherwise, and is then the human's.
6. **The handover before the loop**, recommended, and the human's to choose. A coordinator that enters the loop
   with the dialogue, the list and the brief in its context reads them again at every step. With the brief put for
   approval, the coordinator sends one message with the steps that are pending, one a line, and who takes each:
   the approval, the human's; the two writers opened, the human's, by the two lines of section 2; `/handover`,
   the human's command, before `setup`, since after `setup` nothing is written in the tree; `setup`, the
   coordinator's, right after the handover's records commit; the cut, the human's, a new session with
   `/onwards` or `/compact` in the one that stays; and the human's first word after it, which starts the loop.
7. **The start.** `tdd-forward setup <the budget document>` from the root: it refuses a HEAD on a `unit/` branch
   and anything uncommitted but the document; it makes `unit/<stem>`, commits the brief alone, the core's commit,
   the writers' models and efforts and the `core-ext/` items in the commit's body, and prints the branch, the
   baseline's commit, the document's path and the hash. The keeper is run from the root by its path,
   `target/release/tdd-forward`, written `tdd-forward` in this text. From here until the merge the checkout is
   the unit's: nothing is committed on the main branch, nothing is edited by hand while a writer works, and a
   second unit waits.

## 2. The three sessions

When the unit's brief is approved, and not before, the human opens two terminals beside the coordinator's, a
line of the pending steps (section 1, step 6), in the project's folder, each in the coordinator's own
permission mode, the bypass mode, and each with the deny rule that keeps a writer from `git`:

```
claude --agent test-writer --name test-writer --permission-mode bypassPermissions --disallowedTools "Bash(git *)"
claude --agent code-writer --name code-writer --permission-mode bypassPermissions --disallowedTools "Bash(git *)"
```

Where the project keeps its tests in files of their own, the code writer's line also denies them, as
`"Edit(tests/**)"`. The mode is one for all three because Claude Code holds a message between a session that
skips its permission prompts and one that does not, until the human approves it;
`--dangerously-skip-permissions` is the same mode under its other spelling. A deny rule stops a command as
written and not one wrapped in another: it catches a slip and is no wall.

All three sessions stay open from the unit's start to its merge, so that each writer writes its next step with
what the steps before taught it. The human quits the two writers after the merge, and the next unit's are opened
anew at its brief, so that each starts with its role text and `CLAUDE.md` as they stand then. The name given by
`--name` is the address the coordinator sends to, as `ListAgents` prints it. `ListAgents` lists the sessions of
every folder on the machine, so a name is an address on the whole machine, and the writers of two projects are
not open at the same time. The coordinator stands between the writers; they never send to each other. The human
talks to the coordinator alone and never types into a writer's terminal during a step.

**One step.** The coordinator sends a writer its step, a *do*, with `notify_when_idle`; the refactor's ask
alone goes without it, as section 3 says, since most of its answers ask for no command. The writer edits the
shared state, runs the tests and answers *done* by its own send, or *returned*. The coordinator runs the keeper's
command only after the writer's turn has ended, on the idle notice and never on the send alone, since a writer
may send done and keep editing until its turn ends. A writer that `ListAgents` already lists idle has ended its
turn, and the command may run; a writer is not polled for it. The keeper commits the step or aborts it, and only
after the commit is the other writer sent the next step.

What each message carries, by path where a path serves and never by content:

| from | to | message | what it carries |
|---|---|---|---|
| the coordinator | the test writer | do | one item of the test list, or the feature test's claim; after an amendment, the amended item |
| the coordinator | the code writer | do | the failing test's file and name |
| the coordinator | the code writer | do, after a green | the ask for the refactor's assessment, and the word that the green is committed |
| the coordinator | the code writer | do, at the unit's last step | the feature test's file and name, in every case, whether or not it still fails |
| the coordinator | the test writer | do, a test adapted | a test that stood, by file and name, and the reason the human found it at fault |
| a writer | the coordinator | done | the test writer: the file and the test's name as printed; the code writer: its move |
| the code writer | the coordinator | done, to the refactor's do | what changed, or "nothing to change" |
| a writer | the coordinator | returned | the reason; in the message alone, the test or the code as it would have it |

With a writer's first step of the unit the coordinator also sends the claim and the bounds, the testing
configuration, the structure, the project's rules for its language where it has them, and the dependency's source
the bounds name. The test writer is sent one item and
no more of the test list; the code writer is not sent the test list. The bounds go to the code writer by the
brief's line range, since the document holds the list.

## 3. The loop

The coordinator holds the brief and chose the step, so it gives the keeper what the tree does not hold: the file,
the cycle, the sentence, and the name or the move. The keeper prints the hash it made, or the reason it aborted.
The record is the log, and nothing is written into the budget document.

1. **The feature test's red step.** Send the test writer the claim and its file. Where the bounds have tests
   that stand reshaped in this step, the readers of a door the unit removes or reshapes, the do says so: the
   test writer changes them here, each with its claim and its name standing, so that each passes before and
   after; a reader that no body lets pass on both sides is changed in its item's red, below. On done,
   `tdd-forward red-step <file> --cycle feature --sentence "<the claim>"`. The feature test
   is red before any production code. Where the checkpoint is on it is taken here too, as in a cycle below,
   before item 1 goes to the test writer: the feature test is the claim's own test.
2. **Each cycle, one per item, in the list's order.**
   - **The red step.** Send the test writer item N. On done, `tdd-forward red-step <file> --cycle N --sentence
     "<sentence>"`. Where the bounds have tests that stand changed in this item's red, no
     body of theirs passing on both sides of its green, the do names them, and the code writer's do for the
     green says which tests fail at its opening run beside the one it is sent.
   - **The checkpoint**, when the brief's bounds turn it on: pause after the red commit and report the test to
     the human, with the line that runs it, the configuration's `one-file` line on its file, which they may run
     themselves while the writers are idle; nothing is sent to the code writer until their word. "Go on" means
     the green step. A return of the red is the human's dated line of the brief, an amendment, and the red is
     taken again after it.
   - **The green step.** Send the code writer the failing test by file and name. On done,
     `tdd-forward green-step <file> --cycle N --sentence "<sentence>" --move "<move>"`.
   - **The refactor.** After the green is committed, ask the code writer for the assessment, so that a change
     made for it is never taken into the green's commit. The ask is sent without `notify_when_idle`. "Nothing to
     change" is an answer and leaves no commit: no command follows, so no notice is waited for, and after a `git
     status --short` that shows nothing the next item goes to the test writer. A change is `tdd-forward
     green-step <file> --cycle N --refactor "<what changed>"`, run as any command only after the writer's turn
     has ended: `ListAgents` says whether the writer is idle, and while it is busy a send with
     `notify_when_idle` and no message brings the notice.
   - **A writer's note.** `--note "<text>"` on the step's command, what the writer reported unclear or
     contradictory in what it was sent, into the commit's body. A note that comes with "nothing to change" has
     no commit of its own: it goes on the next step's command, naming the writer and the step it came from.
3. **An abort: the retry, with escalation.** The keeper prints the reason and exits with 1; nothing is
   committed, and the shared state is left as the writer left it. Send the writer the keeper's output once. A
   second abort stops the loop: bring the human the output and the test or the code. What follows is not laid
   down; the human and the coordinator talk it over. The keeper has four reasons. "a writer changed <path>"
   names a path of the harness, the budget document or anything under `harness/` or `.claude/`: restore that
   file, tell the writer, and run the command again. "the step does not follow the state at the head:
   <subject>" names the commit the state was read from: it is the coordinator's own slip, a command for the
   wrong cycle or out of its turn, so no writer is sent it and the command is corrected. "no declared test file
   or region changed", at a red, goes to the test writer, whose step changed no test the testing configuration
   declares. "the tests changed since the last test commit", at a green, with each file or region named, goes
   to the code writer, who changes no test. An exit of 2 is an error and no abort: read it. Run the command
   again only for an error of git's that passes, its index lock; correct the arguments where the usage was
   printed; and bring any other to the human, a `test:` commit that is not the cycle's or nothing to commit at
   a green among them.
4. **A returned.** A writer answers returned in place of done, with its reason. The loop stops. Put the shared
   state back to the head, `git restore .` for the files changed and `git clean -fd` for those added, and settle
   it with the human as an amendment of the brief; the writer's attachment, the test or the code as it would
   have it, is the evidence, and it is never written into the tree. The test writer is then sent the amended
   item, and never the code writer's test. The step is taken again, with `--note "<the reason>"` on its command,
   so that the first red stays in the log and the reason stands in the amendment and in the commit after it.
5. **A step is taken again only after an amendment of the human's.** That is the coordinator's rule, and the
   keeper does not check it: a red after a red of the same cycle, or a green after its green.
6. **A test green on arrival.** A new test that passes when the test writer first runs it has no red; the test
   writer answers returned with that as its reason. This is the one returned at which the tree is left as it is,
   because the human has to find out why the test passes. Then they decide. Kept, commit it by plain git on
   their word, `test: cycle N, <the sentence>, green on arrival (green)`, and go on to the next item. Struck,
   put the tree back to the head, and the human amends the brief.
7. **A test that stood and no longer passes**, other than the unit's feature test, which is red until the
   unit's last step, and the tests the bounds have changed in the open cycle's red, which are red until its
   green. The writer that finds it answers returned, and the human finds out which is at fault. If
   it is the test, send it to the test writer with the reason; it adapts the test's body with its claim and its
   name kept, and on its done the test is committed on the human's word by plain git, as a test green on
   arrival is: `test: cycle N, <the test's sentence>, adapted (green)`, N the cycle that is open, since at a
   numbered cycle `green-step` asks that the last `test:` commit be that cycle's. If it is the code, the code
   writer is sent the failing test and mends its code, a green taken again.
8. **An amendment** is the human's, at any time between two steps: one dated line appended to the brief,
   `Amended <date>: <what changes, and why>`, never an edit of what stood. Call the Skill tool with "test-list"
   to draft it. The human commits it by plain git before the next step, so that it is never in a writer's step,
   under the subject `refactor: unit <stem> amended, <what changes> (green)`. The keeper reads the state from
   the log's subjects and passes over one that is no step's; a subject that began with the brief's own words,
   `refactor: the brief of unit`, would be read as the brief, and the next step refused. An item the amendment
   adds takes the next number of the test list.
9. **The feature test's green step.** When every item is green or named as a run by hand, send the code writer
   the feature test, in every case: the last run of the unit is its, the whole suite with no failure left. It
   writes what the feature test still needs, or finds that the cycles' code already passes it and changes
   nothing. Where the bounds name a program that no test runs, the do names it beside the feature test, by the
   bounds' lines: the code writer writes it in this step, and the human runs it by hand before the gate. On
   done, `tdd-forward green-step <file> --cycle feature --sentence "<the claim>" --move "<move>"`,
   the move the code writer's, or `green by the cycles` where nothing was left to write. With nothing changed
   the keeper still commits, a commit with no change, and still asks for `--move`.
10. **A handover.** The human alone sees a context's size, in the status line under each terminal's prompt, and
    hands a session over on their judgment, only at a commit: `/compact` in a writer's terminal; in the
    coordinator's `/handover`, and then a new session with `/onwards`, or `/compact`. They tell the
    coordinator, and the next commit's note names it, as `--note "handover: test writer, before cycle 5"`;
    where Claude Code's own compaction came first, the note says that. While a unit is open the coordinator
    writes nothing in the tree for a handover, the boot memory alone, and finds the unit's state again from the
    branch's log and the brief. The boot memory is written at
    a handover and not at each step: the log holds where the unit stands. A new session names itself in the note
    of its first commit, as a session that was compacted does.
11. **The mutation run**, by hand where the project's testing configuration names a tool, on the unit's diff,
    its score and survivors read into the acceptance. **And the repeated run**, by hand where the configuration
    names one, for tests that start a process or wait on one: the suite run that many times, its count and its
    failures read into the acceptance. No step of the loop repeats a test, so a test that fails one run in
    hundreds passes every step. A failure there is brought to the human before the gate, as a test that stood
    and no longer passes is, point 7.
12. **A writer's change outside the bounds.** The keeper checks no bounds: it commits every changed file that is
    no path of the harness. So before each command the coordinator reads which files the step changed, `git
    status --short`, against the bounds. A file the bounds leave untouched goes back to the writer, once, as an
    abort's output does: it puts the file back and runs the tests again, or answers returned where its step
    cannot be done without that file. The commit's note says what was put back.

## 4. The gate

The human's: the review of the unit's whole diff and its log. It is not required of them; the word for the merge
is. The coordinator opens with what the writers reported unclear, each with its commit and the reading the writer
took; then the diff, `git diff <main>...unit/<stem> --stat` and then whole, and walks the
human through the change by file against the brief's source, per goal of the unit, what matches, what is missing
and what is added, each with its path and line; then the log, `git log --oneline <main>..unit/<stem>`, read for a
change of scope dressed as a cycle; then one test where a claim matters. The writers' answers and the
coordinator's claims are input and never the gate. An expectation the test list missed is an amendment, and the
loop takes it. A return at the gate is an amendment and more cycles, and the unit comes to the gate again.

## 5. Adopting it

On the human's word: from the root, `git switch <main>`, then `git merge --no-ff unit/<stem>`, every commit
kept, never squashed; the acceptance line committed on the main branch as a records commit, with the mutation
run, the amendments, what was left and the cost, read from the three sessions' transcripts; `git branch -d
unit/<stem>`, which refuses a branch not merged; then the housekeeping commits held back during the unit, the
unit's line in the diary, the plan, the findings, the environment. The unit's line is the date, the unit, its
merge commit and its brief's path. The word for each of these is the human's, and the writing the coordinator's:
it drafts the acceptance line, shows it to the human before their word for the merge, and commits it. A decision
the human made while the unit was open, and that is not the unit's, waited in the boot memory under a heading of
its own, nothing being written in the tree then, written there as the diary's line it is to be: it goes into
the diary with the housekeeping, copied whole, with its change to the documents, and is taken
out of the memory, which no clone and no other session sees. After the merge the unit's change is `git diff
<merge>^1 <merge>` and its log `git log --oneline <merge>^1..<merge>^2`. A pull request carries the log as its
commit list and the same diff as its files view, the acceptance line its description, merged with `gh pr merge
--merge`. What the writers left
to a later unit goes into that unit's brief when its turn comes. After the merge the coordinator tells the human
that the two writers' sessions are to be quit.

## 6. What not to do

- Never write a test or code in the coordinator's session; a need goes to a writer as its step.
- Never give the test writer the code writer's test, or either writer more of the test list than its item.
- Never answer a writer's question on the brief: what it reports unclear goes into the commit's body by `--note`,
  and a step it cannot do as sent is its returned.
- Never commit on the main branch between `setup` and the merge; never commit on the unit's branch by hand but
  the amendment, a test green on arrival and a test adapted, each on the human's word.
- Never squash, amend, rebase or reset: a wrong test is a red taken again after an amendment, a slip a records
  commit, a command's bug fixed forward (`method.md` A2 point 9).
- Never retry an aborted step more than once before the human.
- Never take a step again without an amendment of the human's before it.
- Never edit the brief's text after `setup`; the human appends a dated amendment and commits it.
- Never write a record into the budget document; the log is the record.
- Never type into a writer's terminal during a step; never poll a writer, the idle notice comes.
- Never write in the tree for a handover while a unit is open.
- Never run two units on one checkout: the checkout is the unit's while its branch is open.
