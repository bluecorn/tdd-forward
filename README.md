# tdd-forward

A method and its tool for test-driven development with a language model. The test and the code are written in turn
by separate writers, and the keeper commits each step only after checking its order and what it changed. The
keeper is a command-line tool with no model in it: a state machine whose state is the unit's last commit.

**Status.** The keeper's three commands stand. So far tdd-forward has been used on itself. Not yet seen in use:
an abort and its retry, a returned, an amendment, a step taken again, a test green on arrival, a coordinator
handed over between two steps, and a writer's `/compact`.

**Contents**

- **[What it is](#what-it-is)**
  - [Purpose and guiding principles](#purpose-and-guiding-principles)
- **[Using it: the manual](#using-it-the-manual)**
  - [Using it in a new project](#using-it-in-a-new-project)
  - [One unit, from the dialogue to the merge](#one-unit-from-the-dialogue-to-the-merge)
  - [The dialogue skill](#the-dialogue-skill)
  - [The test list](#the-test-list)
- **[How it works: the specification](#how-it-works-the-specification)**
  - [Concepts and vocabulary](#concepts-and-vocabulary)
  - [The three sessions](#the-three-sessions)
  - [The keeper](#the-keeper)
- **[Why it is this way: the background](#why-it-is-this-way-the-background)**
  - [The TDD it uses, and what it leaves out](#the-tdd-it-uses-and-what-it-leaves-out)
  - [Previous work](#previous-work)
- **[The repository](#the-repository)**
  - [Licence](#licence)
  - [References](#references)

## What it is

### Purpose and guiding principles

The method has four ends. Each is a property of how the work is done, and none is a score:

| the end | what it is, as a property of a workflow |
|---|---|
| no parallel derivation | who writes the test and who writes the code, what each is given, in what order |
| assurance by process | what keeps the order (a prompt or a command-line tool), what is checked at each step, what is kept |
| a human check that is not required | where the human acts, and whether the workflow can run without them |
| a general process | what the workflow depends on: a language, a test framework, a tool |

**How tdd-forward meets each:**

- **No parallel derivation.** When one context writes a test and its code for the same claim, the test states what
  the code does and not what the system should do, and the two agree because they were made together. Here they are
  written in turn, by two writers. The test writer is sent one item of the test list and writes one test. The code
  writer is sent that failing test and is asked for the least code that passes it. The two are kept apart by what
  each is sent and what each may change, not by what each can read. A writer may find that its step cannot be
  done as it was sent. It then answers *returned*. What the human settles after that reaches the test writer as an
  amended item of the test list, and never as the code writer's own test.
- **Assurance by process.** The keeper closes every step, and so it keeps the test first [1]. It commits a test
  only where the step follows the one before and a test was changed, and it commits code only where no test was
  changed. So the test is in the log before the code that answers it. What it refuses is not committed. The
  keeper does not see that the test failed before the code and passes after it. Each writer runs the tests in its
  own turn, and the other writer runs them again before it writes. The log, one commit per step, is what is
  delivered.
- **A human check that is not required.** The steps the keeper closes run without the human, and the order is
  assured without one. The human's check is one of meaning: whether the model understood the process it was to
  follow and the work it was given [12]. It is not obligatory. Where it is made, it is made in two places: at the
  gate, on the unit's whole diff and its log; and after each red step, when the brief turns the checkpoint on.
- **A general process.** The core's texts are the same in every project. The keeper knows no language, no test
  framework and no tool of the project's. A project writes six lines in its own tools. Two say where its tests
  are, and the keeper reads those two. Four are the commands the writers run. The project keeps its own way of
  writing tests in its own files.

**What the four ends do not give:**

- **An error in the brief passes both writers.** What the system should do comes from the test list. It is settled
  with the human before the work, and each item names the fake its test must rule out. The two writers are two
  readings of that one brief.
- **The keeper sees no test fail or pass.** It checks where a step stands and which files it changed, and runs
  nothing. A writer states that a red failed on its claim and that a green passes. The other writer checks the
  statement by its own run when it opens its turn. `(red)` and `(green)` in the log are those statements. Whether
  the merged code passes its suite rests on three things: the writers' runs, the gate, and a project's own run at
  a merge, where it has one.
- **The human's required acts are two: approving the brief, and the word for the merge.** The brief is written
  with the human, and nothing is built until they approve it. The word for the merge is not the check: they may
  give it without reviewing. A second abort, a returned and a test green on arrival also stop the loop for the
  human.
- **The project's lines must answer for the commit, not for the machine.** The writers trust the four lines they
  run. A stale build or a shared folder can make a run answer for the environment, and keeping the lines true to
  the commit is the project's.
- **The writers are not walled in.** They have the shell, to run the tests, and they share the coordinator's
  permission mode, so that the sessions' messages pass without the human. Deny rules keep a writer from `git`. A
  deny rule stops a command as written and not every way to reach it. What holds a writer is its role text, those
  rules and the keeper's invariants.

It runs on Claude Code. Three sessions share one checkout, each from the unit's start to its end. The coordinator
sends each writer its step and runs the keeper. The two writers, the test writer and the code writer, run the
tests and never commit.

This page is the technical brief and the operating manual: what the method is for, how to use it, how it works,
and how it stands beside previous work. `method.md` is the method, sections A1 to A8, in the words of this page.
Its A8 says in one point what the keeper leaves as it is built. Where it and this page disagree, this page
is the design.

Four directives bind every design decision. They were settled in the dialogue that designed the loop.

1. **The four ends above.**
2. **The process before the tools.** The core knows no language, no test framework and no tool. A project gives it
   the lines to run.
3. **The texts a session reads carry the general process alone.** One project's way of writing tests lives in that
   project's files, never in the method, the skills or the role texts.
4. **Efficiency over caution.** No rule for a case that rarely happens; the rare case is the human's to catch by
   hand.

**Two more things follow from them:**

- **The step is sized to the oracle.** Where a command-line tool can judge, the loop runs unattended. Where only a
  person can judge, the step is one judgment long.
- **The log is append-only.** No squash, amend, rebase or reset; a merge is `--no-ff` with every commit kept.

## Using it: the manual

### Using it in a new project

You need git, Claude Code, Rust's `cargo` to build the keeper, and `jq` for the status line. The project itself
can be in any language. The four units measured so far each cost about 180,000 to 360,000 new tokens and 1.9 to
5.3 million read from the cache across both writers. The steps are those of the init skill,
`skills/tdd-forward-init`.

1. **Open a session in the new project's folder**, with `claude`. Nothing is installed on the machine first, no
   clone of tdd-forward's repository and no personal skill: the project's one copy of tdd-forward is its own
   folder `harness/core`, plain files in the project's git, and every text is placed in the project's own
   `.claude/`.
2. **Install.** Say to the session:
   ```
   run git init -b main here if this folder is no git repository, clone https://github.com/bluecorn/tdd-forward.git
   into harness/core, remove harness/core/.git, and follow harness/core/skills/tdd-forward-init/SKILL.md
   ```
   The folder has no skill yet, so the session reads the init skill from the copy. The skill works in six
   steps, each a commit:
   - the repository, and a one-paragraph README from your words;
   - tdd-forward as the copy `harness/core`, made already and committed here, its file `PIN` naming the
     release it is, and the keeper built from it, `target/release/tdd-forward`:
     ```
     cargo build --release --manifest-path harness/core/Cargo.toml --target-dir target
     ```
   - the project's folders from `templates/`: `harness/project/` with `context/`, `environment/`, `testing/` and
     `budget/`, and `harness/core-ext/`;
   - the project's records: `CLAUDE.md`; the plan, the diary and the facts file in `harness/project/planning/`;
     and the commands `/onwards` and `/handover`;
   - the four skills linked, and the two writers' definitions and the settings file copied into `.claude/`;
   - the word to restart.
3. **Restart.** End the session with `/handover` and open a new one, `claude --permission-mode bypassPermissions`,
   with `/onwards`. This ends the session. It is not the handover of step 7, which keeps the session and cuts its
   context. A writer's definition registers only in a session started after it was copied. The new session is
   the coordinator, and step 5 says what its mode means.
4. **Fill the testing configuration.** The new session takes you through seven questions and writes
   `harness/project/testing/configuration.md`. That file says where tests live and how a test states its claim,
   and it holds the six lines: the two the keeper reads and the four commands the writers run.
   `harness/project/context/structure.md`, the parts in build order, is required before the first unit. Two more
   things are asked of you before it:
   - whether rules of your language, or of an architecture, are to bind the writers: they go into
     `harness/project/context/guidelines.md`, in their sources' own words, or the file is deleted;
   - the design's source, rule 5 of your `CLAUDE.md`: what the project follows, and by what criterion a unit may
     leave it. It is written in your words; the session does not word it for you.
5. **Open the two writers when a unit's brief is approved, and quit them after its merge.** They are opened anew
   for each unit, so that each starts with its role text and `CLAUDE.md` as they stand then. The coordinator
   names it among the pending steps it sends you with the brief, step 6. Open each in a terminal of its own in
   the project's folder:
   ```
   claude --agent test-writer --name test-writer --permission-mode bypassPermissions --disallowedTools "Bash(git *)"
   claude --agent code-writer --name code-writer --permission-mode bypassPermissions --disallowedTools "Bash(git *)"
   ```
   - **The mode** is the bypass mode, which is the coordinator's mode: Claude Code holds a message between
     sessions of two different modes until you approve it. In that mode Claude Code "approves everything your
     deny and ask rules don't cover", and its manual says the mode "only makes sense in a disposable container"
     [31].
   - **The name** given by `--name` is the address the coordinator sends to. It is an address on the whole
     machine, so the writers of two projects are not open at the same time.
   - **The definition and the deny rule.** The definition sets the model, the effort and the tools, and the
     deny rule keeps a writer from `git`. Where the project keeps its tests in files of their own, add them for
     the code writer, as `"Edit(tests/**)"`. [The three sessions](#the-three-sessions) says what the mode and
     the deny rules hold and what they do not.
   - **The status line.** Under each terminal's prompt the status line shows the session's role and how full
     its context is, for example `test-writer | context 61200 of 1000000 tokens, 6%`. A session cannot tell its
     own context's size, so this line is where you see it. It comes from `.claude/settings.json`, needs `jq`,
     and stays blank until you have trusted the folder.
   - **The settings file.** The same file turns off Claude Code's idle compaction. Left on, it works by itself:
     when a session of more than 200,000 tokens is left idle for about an hour, Claude Code replaces its context
     by a summary. A writer is left idle in that way while the other works.
6. **Build a unit.** Tell the coordinator what to build. It follows the `tdd-forward` skill: the dialogue, the test
   list, then the brief at `harness/project/budget/<index>-<slug>.md`, then on your word `setup` and the loop.
   With the brief it sends you the steps that are pending, one a line:
   - your approval;
   - the two writers, which you open, step 5;
   - `/handover`, which you type, so that it enters the loop on a short context;
   - its `setup`;
   - the cut, which is yours, a new session with `/onwards` or `/compact`;
   - and your first word after it, which starts the loop.

   The handover is recommended and yours to choose. The first unit is the tracer bullet. The three sessions stay
   open until the unit is merged.
7. **Hand a session over** when its status line shows a context grown too long, and only at a commit. In the
   coordinator's terminal type `/handover`, and then either quit it, open `claude` again and type `/onwards`, or
   type `/compact` and keep the session. In a writer's terminal type `/compact`. Tell the coordinator, so that
   the note of the next commit names the handover.
8. **Hold the gate.** The coordinator opens with what the writers reported unclear, each with its commit and the
   reading the writer took; it answers no question of a writer's on the brief. Read the unit's whole diff and its
   log, then accept or return it:
   ```
   git diff <main>...unit/<stem>
   git log --oneline <main>..unit/<stem>
   ```
9. **Merge** on your word, `--no-ff`. The new main is the next unit's baseline. Then quit the two writers: the
   next unit's are opened when its brief is approved.

**Taking a newer release.** Remove the folder `harness/core`, make the copy again as in step 2, rebuild the
keeper, repeat the linking and copying of step 2, and commit. Open the sessions anew after it. `harness/core/PIN`
names the release the copy is.

**Changing the method.** A project's own change to the method goes into `harness/core-ext/`: a skill or a role
text of the same name there takes the core's place, and a new name adds one. A change that needs the files of
`harness/core` themselves may be contributed upstream, as a pull request or an issue at tdd-forward's
repository; it is not merged there, but applied where the releases are made, and it comes back with the next
release. A change made directly in `harness/core` is overridden when a newer release is taken, since the folder
is made again: contribute it first, or keep it in `harness/core-ext/`.

**The project's folder, once tdd-forward is installed and the first unit is built:**

```
<project>/
├─ README.md                    the project's page; one paragraph from your words at the install
├─ CLAUDE.md                    the project's rules, the design's source among them; read at every boot
├─ .gitignore                   keeps the keeper's build and this machine's values out of git
├─ <the product>                its code and its tests, where the testing configuration says they live
├─ target/release/tdd-forward   the keeper, built from the core; not in git
├─ harness/
│  ├─ core/                     tdd-forward, a copy of one release, which its PIN names: the method, the skills,
│  │                            the role texts, the templates and the keeper's source; made again at a newer one
│  ├─ core-ext/                 this project's changes to the core, and findings.md, what using it taught
│  └─ project/
│     ├─ planning/
│     │  ├─ next-action.md      the plan: what is built, what is open, the next action; read at every boot
│     │  ├─ diary.md            one line a decision, one a unit's merge; read at no boot
│     │  └─ <facts>.md          what was read for a dialogue, with paths and lines
│     ├─ context/
│     │  ├─ structure.md        the parts in build order; required
│     │  ├─ may-read.md         what the writers may read outside the tree
│     │  └─ guidelines.md       the rules of the language, where the project has them
│     ├─ testing/
│     │  └─ configuration.md    how this project tests, and the six lines
│     ├─ environment/
│     │  ├─ environment.md      where a run happens
│     │  └─ instance.local.md   this machine's values; not in git
│     └─ budget/
│        ├─ README.md           how a unit is numbered
│        └─ 0001-<slug>.md      a unit's brief, then its acceptance; one file a unit
└─ .claude/
   ├─ skills/                   the four skills, each a link into harness/core/skills
   ├─ agents/                   test-writer.md and code-writer.md, copied from the core
   ├─ commands/                 onwards.md and handover.md, the boot of a session and its close or its cut
   └─ settings.json             the status line; no idle compaction

in git, and not in the folder:
   <main>                       every text as it was
   unit/0001-<slug>             a unit's log, one commit a step, kept whole by the merge
```

The install's steps make everything but the product and the budget documents, which the units add. A file under
`harness/project/` holds what is true now and is changed in place; the diary alone is a history, with lines only
ever added. `method.md` A7 has the same tree, with the rule of the records.

### One unit, from the dialogue to the merge

```
 who                           the work, in time              what it leaves
 the human, coordinator        1  the dialogue                facts in the facts file, decisions in the diary
 the human, coordinator        2  the brief                   claim, test list and bounds, uncommitted on main
 the human                     ▸  approves the brief          nothing is built before it; then the word to start
 the human                     ▸  opens the two writers       a terminal each; they live until the merge
 coordinator, keeper           3  setup                       the branch unit/<stem>, the brief its first commit
 ┌─ the outer loop: the feature test ──────────────────────────────────────────────────────────────────────────┐
 │ test writer, keeper         4  red-step feature            test: the feature test, <claim> (red)            │
 │ ┌─ the inner loop, once per test list item ───────────────────────────────────────────────────────────────┐ │
 │ │ test writer, keeper       5  red-step N                  test: cycle N, <sentence> (red)           ◀─╮  │ │
 │ │ code writer, keeper       6  green-step N                feat: cycle N, <sentence>, <move> (green)   │  │ │
 │ │ code writer, keeper       7  green-step N --refactor     refactor: cycle N, <what changed> (green) ──╯  │ │
 │ └─────────────────────────────────────────────────────────────────────────────────────────────────────────┘ │
 │ code writer, keeper         8  green-step feature          feat: the feature test, <claim>, <move> (green)  │
 ├─ the loop stops and waits for the human ────────────────────────────────────────────────────────────────────┤
 │ the human                   ▸  the checkpoint, if it is on reads each red before any code; may return it    │
 │ the human, a writer         ▸  a returned                  the human's amendment; then the step again       │
 │ the human                   ▸  a second abort              is sent the test or the code, and the output     │
 │ the human                   ▸  a test green on arrival     kept on their word, or struck by an amendment    │
 ├─ the human may, on their own ───────────────────────────────────────────────────────────────────────────────┤
 │ the human                   ▸  an amendment, between steps a dated line of the brief, which they commit     │
 │ the human                   ▸  a handover, at a commit     nothing in the tree; the next commit's note      │
 └─────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
 by hand                       9  the runs before the gate    mutation and repeated runs, where the project has them
 the human                     10 the gate                    the whole diff and the log read; accept or return
 the human, coordinator        11 the merge, --no-ff          on their word; every commit kept; the acceptance line
 the human, coordinator        12 after the merge             the diary's line, the plan; the two writers quit
```

- **The human's part.** Two things are required of the human: to approve the brief, and to give the word for the
  merge. Rows 4 to 8 run without them. The loop stops and waits for them in four cases, and they may step in on
  their own in two; the drawing marks all six with ▸, as it marks their two acts before `setup`. The gate's
  review is theirs to make, and the method does not require it. They talk to the coordinator alone and never
  type into a writer's terminal during a step.
- **Rows 1 and 2** end in the brief: the claim, the test list and the bounds. How the list is made has a section
  of its own, "The test list". Nothing is built until the human approves the brief and gives the word to start.
  With the approval they open the two writers, each in a terminal of its own.
- **Rows 4 to 8** are each a writer's turn and then the keeper's command. The writer writes and runs; the
  keeper checks the step and commits it, and runs nothing.
- **Each writer runs the tests.** In rows 4 and 5 the test writer first runs what stands and sees it pass, then
  sees its new test fail on its claim. In rows 6 to 8 the code writer first sees the test it was sent fail, then
  sees the tests pass. The whole suite is run by the writers alone: by the code writer before it says done, and
  by the test writer when it opens its next turn. Through the cycles one failure is expected in that run: the
  unit's feature test, which is red until row 8. The last run of a unit is the code writer's, before its done at
  row 8, and no writer's turn follows it. It is sent the feature test there in every case, and where the cycles'
  code already passes it, it changes nothing.
- **Row 7** happens only when the code writer's assessment changes something. "Nothing to change" is an answer and
  leaves no commit. The coordinator asks for the assessment after the green is committed, so a change made for it
  is never taken into the green's commit.
- **The retry, with escalation.** After an abort the writer is sent the keeper's output once. A second abort
  stops the loop. It is escalated to the human, who is given the output and the test or the code. What follows is
  not laid down. The human and the coordinator talk it over, and may find a solution.
- **The checkpoint** is a switch in the brief's bounds, off unless the brief says on. It is taken after each red
  commit, the feature test's among them, and its report gives the line that runs the test. When it is on, the
  coordinator pauses after each red commit, so that the human reads the test before any code exists. The human's
  return of a red is a dated line of the brief, and the red is taken again after it.
- **A returned.** A writer answers returned in place of done. The loop stops, the coordinator puts the shared
  state back to the head, and the human and the coordinator settle it as an amendment of the brief. The step is
  then taken again.
- **A test green on arrival.** A new test that passes when the test writer first runs it has no red. The test
  writer answers returned, with that as its reason. This is the one returned at which the tree is left as it is,
  because the human has to find out why the test passes [1] and cannot do so once the test is gone. Then they
  decide. Kept, it is committed by plain git on their word, and the loop goes on to the next item. Struck, the
  tree is put back to the head and the brief is amended.
- **An amendment** is the human's, at any time between two steps: a dated line appended to the brief. It is never
  an edit of what stood. Its form is one line at the brief's end: `Amended <date>: <what changes, and why>`. An
  item it adds takes the next number of the test list. The human commits it by plain git before the next step.
- **A return at the gate** is an amendment and more cycles, and the unit comes to the gate again.
- **Row 9** depends on the project's language and platform. Its testing configuration names the mutation tool
  and its line, or says there is none. Where there is one, it is run by hand on the unit's diff before the gate.
  With it, where the testing configuration names one, goes a repeated run of the suite, for tests that start a
  process or wait on one: no step of the loop repeats a test, so a test that fails one run in hundreds passes
  every step.
- **Row 12** is what the unit held back: its line in the diary and the plan, committed on the main branch after
  the merge. Then the human quits the two writers; the next unit's are opened when its brief is approved.
- **A handover.** The status line under each terminal's prompt shows how full that session's context is; the
  session itself cannot see it. When a context has grown too long, the human hands the session over. When to do
  it is their judgment. It is done only at a commit, and before Claude Code compacts the context by itself at the
  window's end.
  - In the coordinator's terminal the command is `/handover`, and then one of two ways: a new session with
    `/onwards`, which reads the records and each text as it stands, or `/compact`, by which the session stays,
    with its name, and its context is replaced by a summary.
  - In a writer's terminal it is `/compact`, a writer opened anew having lost what the unit taught it.
  - What the summary keeps is worded by the section "Compact Instructions" of the project's `CLAUDE.md`: the
    unit's claim and bounds; the items done, with their tests' names; what was returned and how it was settled;
    what the writer learned of the code and the runner; where the unit stands. The section also says that the
    plan and the boot memory are read after it.
  - The human tells the coordinator, and the note of the next commit names the handover; where Claude Code's
    own compaction came first, the note says that. While a unit is open, the coordinator writes nothing in the
    tree for a handover.
- **The record** of the unit is the log of its branch. Nothing is written twice.

### The dialogue skill

`skills/dialogue` is how a decision is made before anything is built. The session walks the tree of decisions with
you until no assumption is left unsaid, and each decision ends in your own statement.

**When it is used:**

- once per project, right after the install: the configuration dialogue of step 4;
- at the head of every unit, before its brief, called by the `tdd-forward` skill;
- on your word, "dialogue", for a plan or a decision outside a unit.

**How a dialogue goes:**

1. **The pre-read.** The session reads the sources the questions will rest on and records each fact, with its path
   and line, in the project's facts file. It finds the facts itself and asks you for none.
2. **The opening.** One message: the facts in a line each, what is already settled, what the session will assume,
   and the questions it cannot predict. You may correct a fact, object to a thing assumed or reorder the
   questions.
3. **One question a round**, depth first. A question is open: it comes with the facts that bear on it and with no
   answers to pick from. The session says your answer back, and then tests it against the facts: a consequence,
   a case at an edge, a conflict with an earlier decision.
4. **A fork that remains.** Only where you have said what you want and the sources still hold more than one way,
   or when you ask for them, the session lays the ways side by side. Each is grounded in a source or labelled as
   a divergence, and the question ends in a recommendation, which your "yes" takes.
5. **The record.** Each decision is written the same round as a line of the project's diary: the date, the
   decision, your statement quoted as you typed it, and for a fork the ways not taken. What the decision changes
   in the project's documents is changed in place, in the same commit.
6. **The end.** When no path is left open, the test list is made from what was settled, by the skill `test-list`,
   and the brief is written with it. Nothing is built until you approve it.

**Why it has this form:**

- **Each decision on disk.** The method builds from what a dialogue settles: the test list is made from it, the
  next session finds it in the project's documents, and the gate checks the unit against it. A decision that
  lives in the conversation alone is lost at the next session, so each is written the round it is made.
- **The facts first.** A question rests on facts, so they are read and recorded before the first question, and a
  fact is corrected before anything is built on it. The price is a wait at the start.
- **One question a round.** One answer can change the next question, and one decision a round is one line of
  the diary a round. The price is more rounds.
- **No answers attached.** A question that comes with its answers gets the session's answer back, and an open one
  gets yours. Where every question comes with its options and a recommendation, one answer is nearly the obvious
  one and the others are its variants. At a fork
  the ways are as many as the sources give, each grounded to the same depth, and none is added for its own sake.
- **Every path to its leaf.** The test list is made from the paths, so none is left open; the skill's section 4
  says what a unit's dialogue has to cover.
- **In a project, not anywhere.** It presumes a facts file and a diary, which hold the facts and the
  decisions.

The practice itself, questioning a person about a plan before anything is built, was met in a skill of Matt
Pocock's [16]. The skill's text is this project's own, every sentence, and it depends on no other author's
skill.

### The test list

The test list is made at the head of a unit, in rows 1 and 2 of the table under "One unit, from the dialogue to the
merge": after the dialogue, and with the brief. It is settled with the human before anything is built, and no writer
writes it. The coordinator makes it by the skill `test-list`, and amends it by the same skill. What goes on it
and in what order follows Beck [1]:

1. **The claim.** One sentence about the system. It becomes the feature test's name.
2. **The dialogue.** The coordinator walks the feature with the human, one question a round, and follows each path
   to its leaf. A leaf is an outcome, and it may or may not be a failure. The question behind every round is
   Beck's: what set of tests, when passed, will show that the code does what the claim says. Each outcome that
   a test can show is an expectation.
3. **One item for each expectation.** An item gives the expectation, the sentence that will be the test's
   name, the test's file, and the fake its test must rule out, where one is plausible:

   ```
   <expectation> → "<the test's sentence>", <file>; <the fake it rules out>
   ```

   Where no test can reach an expectation, the item names a run by hand and says so.
4. **The order.** The items are numbered, and the cycles run in that order. The first is the smallest: a case
   that does nothing, or one whose input and output are trivially easy to find. Each item after it is one step
   from what stands: it teaches something, and it can be passed with confidence. Where no item is one step, a
   smaller item is added before it. The list goes from the known to the unknown.
5. **The checks, before `setup`.** An item whose mechanism another item already gives is folded into it. A
   decision that no behaviour can show gets no item and stays in the bounds. The list says what is tested and
   never how: a test's body is the test writer's.
6. **The human's approval.** The brief is the human's, written with the coordinator's help, and nothing is
   built until they approve it. After `setup` the list grows only by an amendment, an item added at its end.

An item, from the unit that built `red-step`: the expectation was that a change set holding a path under
`harness/` or `.claude/` is refused, with the paths named. Its sentence is "a change set with a path under
harness/ or .claude/ is refused, the paths named", its file is `src/red_step.rs`, and the fake it rules out is a
check that matches the two folder names alone and not the paths under them.

## How it works: the specification

### Concepts and vocabulary

The concepts come from four fields, and a reader, human or model, should know which. Test-driven development comes
first: where it has a word for a thing, this page uses that word.

- **Test-driven development:** red, green, refactor, cycle, step, test list, item, stub, fake it, triangulate, the
  obvious implementation.
- **Concurrent programming and distributed systems:** coordinator, shared state, dispatch, completion signal,
  retry with escalation, checkpoint.
- **Databases and transaction processing:** transaction, atomic commit, abort, invariants, append-only log.
- **General engineering:** specification, baseline, review and acceptance, state machine.

Test-driven development names what is done: a test list, and for each test a cycle of steps, red, green and
refactor. It has no words for who does a step or how a step is committed, and the other fields name that. Their
frame is **software transactional memory** [13, 14], which is concurrent programming's own use of the
transaction. Several parties run transactions against a shared state. At commit the invariants are checked, and
the transaction either commits atomically or aborts. An aborted transaction is retried. Here the writers are
those parties, each step is committed as such a transaction, and the keeper is what checks and commits.

**The concepts from test-driven development [1, 2, 3]:**

- **Step**: one change put to the keeper. A writer edits, and then the keeper commits or aborts. A red step adds
  one failing test; a green step adds the least code that passes it; a refactor step changes the code and keeps
  it green.
- **Cycle**: one test, from its red step to its refactor.
- **Test list**: the tests of a unit, written before the work. Each item gives an expectation of the feature test
  and the test that makes it true. There is one cycle per item, and the cycles run in the list's order. The list
  grows only by an amendment.
- **Red**, **green**: what a file's tests do at a commit, as the writer that ran them saw it. The state of a unit
  is the head commit of its branch.
- **Stub**: the least code that lets a test compile: a name, a signature and a neutral answer.
- **Fake**: the dumbest code that would pass a test, such as a constant returned. An item of the test list names the
  fake its test must rule out.

The concepts from the other fields. Each stands beside the loop's older word, for a reader who meets the older
word in the records:

| the concept | the loop's older word | what it means here |
|---|---|---|
| the coordinator | the main session | sends a writer its step, runs the keeper, retries an abort once, then escalates |
| the shared state | the working tree | where the writers write and the keeper reads, on the branch `unit/<stem>` |
| the invariants | the guard | what a step must satisfy to be committed; they are listed under "The keeper" |
| an abort | a refusal | the reason printed, nothing committed; the step is retried once, then escalated to the human |
| the log | the history | append-only: one commit per step, forward only, nothing rewritten |
| the dispatch | do | the coordinator's message that sends a writer its step |
| the completion signal | done, the idle notice | the writer's message that its step is written and run |
| the retry with escalation | once more, then the human | the coordinator's loop around an abort |
| the checkpoint | the reviewed red | the coordinator pauses after a red commit for the human's word |
| the baseline | the base, the anchor | the main branch's commit the unit starts from |

**The method's own vocabulary:**

- **Unit**: one piece of work, with one budget document, one feature test and one branch, `unit/<stem>`, from its
  setup to its merge.
- **Budget document**: the unit's file under `harness/project/budget/`. It holds the brief and, after the gate, the
  acceptance.
- **Brief**: the unit's specification, written before the work: the claim, the test list and the bounds.
- **Claim**: one sentence about the system, which is the feature test's name.
- **Bounds**: the parts the unit may touch, what it may read, the names decided.
- **Feature test**: the unit's one test of its claim, written first and red until the unit's end. Kent Beck calls
  such a test an application-level test [1], Freeman and Pryce an acceptance test [6].
- **Move**: how a green was reached: fake it, triangulate, or the obvious implementation. The three are Beck's, who
  calls them strategies for getting to green [1].
- **Writers**: the test writer and the code writer, a session each. Each lives for the unit, runs the tests in
  its own turn and never commits.
- **Keeper**: the command-line tool that closes every step, a state machine with three commands, `setup`,
  `red-step` and `green-step`. It keeps the order of the steps and the log: it checks a step's invariants and
  commits, or aborts, and it runs nothing.
- **Gate**: the human's review and acceptance of the unit's whole diff and its log, before the merge.
- **Record**: the log of the unit's branch, read at the gate.
- **Amendment**: a dated line the human appends to the brief and commits. It is never an edit of what stood.
- **Returned**: a writer's answer in place of done, with its reason: the step cannot be done as it was sent. It
  stops the loop for the human, and what is settled is an amendment, or their word to keep a test green on
  arrival.
- **Handover**: a session's context cut at a commit and replaced by a summary, on the human's word, when it has
  grown too long.
- **Plan**: `harness/project/planning/next-action.md`, the present state of the project: what is built, what is
  open with the human, the next action and the revisits. It is read at every boot.
- **Diary**: the project's dated account, `harness/project/planning/diary.md`: one line for each decision of the
  human's that settles a thing, and one for each unit's merge. The project's other documents hold the present
  state and are changed in place, and git keeps each text as it was.

One word is from the field of AI agents, and it names the folder the method lives in. A **harness** is what
stands around a model and makes it an agent: its loop, its tools and its context [36, 37]. Claude Code is a
general one. tdd-forward is a task-specific one built on it [38]: in a project, the folder `harness/` and what
is placed in `.claude/`.

`method.md` A3 has the words, with what is composed of what.

### The three sessions

```
                                    the human ◀┄ reads the whole diff and the log at the gate ┄┄┄┄┄┄┄┄┄┄╮
         answers, the brief, "go",    │   ▲ questions, a returned to settle,                            ┆
   an amendment, accept or return     ▼   │ the walk at the gate                                        ┆
                        ┌───────────────────────────────┐                                               ┆
  ╭─────────────────────┤        the coordinator        │                                               ┆
  │                     │            claude             │                                               ┆
  │                     └───────────────────────────────┘                                               ┆
  │  do: one item of the    │  ▲                 │  ▲  do: one failing test                             ┆
  │      test list          ▼  │ done, returned  ▼  │  done, returned                                   ┆
  │  ┌────────────────────────────┐           ┌────────────────────────────┐  the writers: each lives   ┆
  │  │      the test writer       │           │      the code writer       │  for the unit, runs the    ┆
  │  │ claude --agent test-writer │           │ claude --agent code-writer │  tests, never commits, no  ┆
  │  └────────────────────────────┘           └────────────────────────────┘  word to the other writer  ┆
  │                 ┆ one test, its stubs;                  ┆ the least code;                           ┆
  │                 ▼ runs the tests                        ▼ runs the tests                            ┆
  │  ┌─────────────────────────────────────────────────────────────────────┐                            ┆
  │  │             the shared state of the branch unit/<stem>              │                            ┆
  │  └─────────────────────────────────────────────────────────────────────┘                            ┆
  │                                     ▲  reads the head and the tree, runs nothing                    ┆
  │ runs each command                   ┆                                                               ┆
  │                     ┌───────────────────────────────┐                                               ┆
  ╰────────────────────▶│    the keeper, tdd-forward    │◀┄┄┄ the testing configuration: two of         ┆
                        │ setup · red-step · green-step │     its six lines, where the tests are;       ┆
                        └───────────────────────────────┘     the writers run the other four            ┆
                                        ┆  a commit of the state it checked, or an abort                ┆
                                        ▼                                                               ┆
           the append-only log: one commit per state ┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄┄╯

           ──▶  a message or a command          ┄┄▶  a read, a write or a run of the files and commits
```

- **The coordinator**, `claude`, is the session the human talks to; Claude Code calls it the main session, and
  the status line under its prompt says so. It holds the dialogue, writes the brief with the human, sends each
  writer its step, runs the keeper, retries an aborted step once and brings the unit to the gate. It never writes
  a test or code.
- **The test writer**, `claude --agent test-writer`, writes one test from one item of the test list, and
  the stubs the test needs to compile. It is sent that item and no more of the test list. It opens its turn by
  running what stands and seeing it pass, and closes it by seeing its new test fail on its claim.
- **The code writer**, `claude --agent code-writer`, writes the least code for one failing test, names its
  move and assesses the refactor. It opens its turn by running the test it was sent and seeing it fail, and closes
  it by seeing the tests pass. It is not sent the test list, and the keeper refuses a step in which a test was
  changed.

One cycle passes between them like this. An arrow is a message, and the keeper's line is the coordinator running
a command; the commit it makes stands to the right of it.

```
the test writer                         the coordinator                                 the code writer
       │                                       │                                               │
       │◀──── do: item N of the test list ─────│                                               │
       │ runs what stands: it passes           │                                               │
       │ writes test N and its stubs           │                                               │
       │ runs test N: it fails on its claim    │                                               │
       │────── done: the file, the name ──────▶│                                               │
       │                the keeper, red-step N │┄▶ test: cycle N, <sentence> (red)             │
       │                                       │──────────── do: the failing test ────────────▶│
       │                                       │                         runs test N: it fails │
       │                                       │                         writes the least code │
       │                                       │                     runs the tests: they pass │
       │                                       │◀────────────── done: the move ────────────────│
       │              the keeper, green-step N │┄▶ feat: cycle N, <sentence>, <move> (green)   │
       │                                       │──────── do: the refactor's assessment ───────▶│
       │                                       │◀ done: what changed, or "nothing to change" ──│
       │  on a change, green-step N --refactor │┄▶ refactor: cycle N, <what changed> (green)   │
       │◀─────────── do: item N+1 ─────────────│                                               │
       │                                       │                                               │

 "passes", in both runs: all but the unit's feature test, which is red until the unit's last step

 in place of done, from either writer, here the code writer:
       │                                       │                                               │
       │                                       │◀─────────── returned: the reason ─────────────│
       │        puts the tree back to the head │◀─▶ the human: an amendment of the brief       │
       │◀─────── do: the amended item ─────────│ the step is taken again                       │
       │                                       │                                               │
```

**What each message carries:**

| from | to | message | what it carries |
|---|---|---|---|
| the coordinator | the test writer | do | one item of the test list, or the feature test's claim; after an amendment, the amended item |
| the coordinator | the code writer | do | the failing test's file and name |
| the coordinator | the code writer | do, after a green | the ask for the refactor's assessment, and the word that the green is committed |
| a writer | the coordinator | done | the test writer: the file and the test's name; the code writer: its move |
| the code writer | the coordinator | done, to the refactor's do | what changed, or "nothing to change" |
| a writer | the coordinator | returned | the reason; in the message alone, the test or the code as it would have it |

- **One step.** The coordinator sends a writer its step over Claude Code's channel between sessions: *do*. The
  writer edits the shared state, runs the tests and answers *done* by its own message. On that completion signal
  the coordinator runs the keeper, which commits the step or aborts it, and only then sends the other writer
  the next step. The writers never send to each other.
- **Returned.** A writer may find that its step cannot be done as it was sent. It then answers *returned* in
  place of done, with its reason. The code writer does so when the test cannot validate the code it finds it has
  to write. The test writer does so in three cases: an item cannot be tested as written, a test that stood no
  longer passes, or its new test passes on its first run. The writer may attach the test or the code as it would
  have it, in the message and never in the tree, and the code writer never changes a test. The loop stops. The
  coordinator puts the tree back to the head, and the human and the coordinator settle it as an amendment of the
  brief. Where the new test passed on its first run, the tree is left as it is until the human decides; see "One
  unit".
- **A session's life.** All three sessions run from the unit's start to its end, so that each writer writes its
  next step with what the steps before taught it. A session whose context has grown too long is handed over; see
  "One unit".
- **What keeps the writers apart** is what each is sent. Both may read the whole tree, and the unit's brief, with
  its test list, is in the tree.
- **What the tools enforce, and what the role texts ask.** A writer has the shell, to run the tests. Deny rules on
  its command line refuse it `git`, and refuse the code writer the tests' files where a project keeps its tests in
  files of their own. They stop a command as written and not one wrapped in another, so they catch a slip and are
  no wall. Three things are rules of its role text: a writer never commits, changes its own files alone, and
  sends no word to the other writer. The keeper's invariants stand behind the first two.

The three sessions are opened in one permission mode, the bypass mode. Claude Code holds a message between a
session that skips its permission prompts and one that does not, until the human approves it. So a writer opened
in another mode than the coordinator's stops the loop at every message.

### The keeper

The keeper is a state machine, built as a command-line tool with no model in it: `tdd-forward`, with three
commands. The states are a unit's, drawn below. The state a unit is in is the head commit of its branch, and the
keeper holds none of its own between calls. Each command closes one step: it takes the unit from one committed
state to the next where the step's invariants hold, or aborts and leaves the state as it was. It checks where the
unit stands and what the step changed, and it runs nothing: no test, no format line, no suite. The coordinator
sends the next step only after the commit, which is how the keeper controls the exchange between the sessions.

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

Here `f` is the feature test and `n` an item of the test list; `red-step f` stands for
`red-step <file> --cycle feature …`. A step is taken again only after an amendment of the human's. That is the
coordinator's rule, from its skill, and the keeper does not check it.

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

**The invariants:**

- **The start's invariants.** The checkout is on a branch not named `unit/…`, and the status lists one file alone,
  the budget document, which lies under `harness/project/budget/`.
- **The red's invariants.** The step follows the state at the head; a declared test file or region changed; no
  path of the harness changed.
- **The green's invariants.** The step follows the state at the head; every declared test file and region is as
  the last `test:` commit left it; no path of the harness changed.
- **A step follows the head** when it is the next of its cycle: the feature test's red after the brief; a
  cycle's red after the feature test's red or after any green; a green after its red, and the feature test's
  green after a green of any cycle; a refactor after its own green. A step taken again follows the head too: a
  red after a red of the same cycle, or a green after its green. Its note carries the reason. The keeper does
  not look for an amendment before it. Any other step is aborted with `the step does not follow the state at the
  head:` and the subject of the commit the state was read from; a red in which no declared test changed is
  aborted with `no declared test file or region changed`.
- **A path of the harness** is the budget document or anything under `harness/` or `.claude/`.

**What the table and the drawing rest on:**

- **A state is a commit**, the head of the unit's branch. From BRIEF on, each state is a commit the keeper made.
  The keeper reads it from the log's subjects: the last one, from the head back, that is the brief's or a
  step's, red or green by its tag. A commit made by hand under any other subject is passed over and changes no
  state. The keeper commits under the author git is configured with, as a commit made by hand does. So the log
  does not tell the keeper's commits from those made by hand. It keeps the order of the steps, and each commit
  keeps the files it changed. That each step went through the keeper rests on the coordinator's skill, on a
  writer's role text and on the deny rules that keep a writer from `git`.
- **A pending edit is no state.** It is one party's change to the shared state, not yet committed: it sits on the
  arrow, and the command that closes it commits the step.
- **A red and a green are a writer's statement.** The keeper commits `(red)` where a test changed and `(green)`
  where none did. The writer saw in its own run that the test failed on its claim, or that the tests pass. The
  other writer sees the same again when it opens its turn.
- **An abort is no arrow.** The keeper prints the reason and exits with 1. Nothing is committed, the state stays,
  and the shared state is left as the writer left it. The step is retried once, with the output sent to the
  writer. A second abort is escalated to the human. An error is exit 2.
- **A returned is no state and no abort.** Nothing is committed, and the coordinator puts the shared state back to
  the head; at a test green on arrival it does so only if the human strikes the test. The human's amendment is
  the next commit and the step is taken again after it, so the first red stays in the log. The reason stands in
  the amendment and in the note of the commit that follows.
- **A test that stood and no longer passes.** The writer that finds it answers returned, and the human finds out
  which is at fault. If it is the test, the test is adapted with its claim kept, and it is committed on the
  human's word, as a test green on arrival is. If it is the code, the code writer mends it, which is a green
  taken again.
- **The human's arrows** are not the keeper's:
  - the brief, before `setup`;
  - the checkpoint, a pause in RED(n) when the brief turns it on;
  - a test green on arrival, kept by plain git on the human's word, its subject a step's and read as that
    cycle's green;
  - an amendment, a records commit that changes no state, its subject `refactor: unit <stem> amended, <what
    changes> (green)`, which is no step's and does not begin as the brief's does. It also answers a returned,
    and it carries the human's own return of a red at the checkpoint;
  - the gate and the merge;
  - a return at the gate, which leads to an amendment and back into the cycles.

The forms run from the project's root. The binary is `target/release/tdd-forward`, written `tdd-forward` here.

```
tdd-forward setup <budget-document>
tdd-forward red-step <file> --cycle <N|feature> --sentence "<sentence>" [--note "<text>"]
tdd-forward green-step <file> --cycle <N|feature> --sentence "<sentence>" --move "<move>" [--note "<text>"]
tdd-forward green-step <file> --cycle <N|feature> --refactor "<what changed>" [--note "<text>"]
```

At the feature test's green the keeper commits even with nothing changed, and still takes `--move`. The argument
`<file>` names the step's file for the reader of the command and is read by neither form.

`--note` holds what the log should keep and no other option carries: the reason, in the commit of a step taken
again after an amendment; the handover, in the first commit after one; and that Claude Code's own compaction came
first, where it did.

A project's part is one fenced block of six lines in `harness/project/testing/configuration.md`, in its own tools.
The keeper reads the first two, where the project's tests are. The other four are the commands a writer runs
in its turn. tdd-forward's own, as an example:

```
tests: tests/
test-region: #[cfg(test)]
one-file: sh harness/project/testing/one-file.sh {file}
suite: cargo test
format: cargo fmt --all --check
analyze: cargo clippy --workspace --all-targets -- -D warnings
```

## Why it is this way: the background

### The TDD it uses, and what it leaves out

Test-driven development was developed by Kent Beck [3], and his book is the reference here [1]. The method keeps
his cycle, changes seven of his practices so that two writers and the keeper can hold the order, and leaves
three out.

**Used as its authors give it:**

- **Red, green, refactor.** Beck's mantra. A cycle is one test: a red step, a green step and a refactor.
- **Test first.** The test is written before the code it tests.
- **The three ways to green.** Fake it, triangulate, or the obvious implementation. Beck calls them strategies.
  Here they are moves: the code writer names the one it used and the commit carries it.
- **Defect insertion.** Beck's way to judge the tests: "change the meaning of a line of code and a test should
  break". Here it is the mutation run, by hand before the gate, with the tool the project's testing
  configuration names. Whether there is one depends on the project's language and platform.
- **The feature test.** Freeman and Pryce start each feature with an acceptance test [6], and Beck's own first
  test "is often at a higher level, more like an application test, than the following tests" [1]. Here a unit's
  claim is written first as its feature test, committed red before any production code, and green only at the
  unit's end. The cycles of the test list run inside it: an outer loop and an inner one.

**Used with a change:**

- **The test list.** Beck writes it before he begins, "a list of all the tests you know you will have to
  write", and it holds his refactorings too. He picks the next test as he goes, one "that will teach you
  something and that you are confident you can implement", and writes down each new test the work shows him.
  Here the list is made by his rules, but in the brief and before the work: it holds tests alone, its order is
  set there, and a test found during the work reaches it only by an amendment. It is where the human settles
  what the system should do. No test is written that is not on it. How it is made, by the skill `test-list`,
  has its own section, "The test list".
- **The size of a step.** Beck varies it: "There is no right step size". Here a cycle is always one test, because
  one test is what one step commits and what the code writer is sent. A test that turns out too big Beck
  replaces by a smaller one, his Child Test. Here the writer answers returned, and the item is changed or
  split by an amendment.
- **Running the tests.** Beck runs all the tests at the red and again at the green, and the one who wrote the test
  sees it fail. Here each writer runs them in its own turn: the test writer runs what stands and sees it pass,
  then sees its new test fail; the code writer sees that test fail, then sees the tests pass. So each run is seen
  twice, by the writer who wrote and by the other, and not by the keeper.
- **The refactor.** Beck's removes duplication between the test and the code. Here the code writer refactors the
  code alone and may not change a test.
- **The stub.** Beck's does the least that lets the test compile. Here it must also answer a neutral value and not
  throw, so that the test fails on its claim and not on a crash. The test writer sees the failure in its own run,
  and the code writer sees it again before it writes.
- **The check-in.** Beck's rule in a team is "Leave all of the tests running". Here every state is committed on the
  unit's branch, the red too. It is the merge that is green.
- **Design found through the tests.** Beck: "We must design organically, with running code providing feedback
  between decisions." Here the design is settled at the dialogue and written in the brief, and what a writer finds
  while it writes comes back as a returned: the human and the coordinator settle it and amend the brief. The
  tests then verify the design at the boundary, guard later units and leave the record.

**Left out, on purpose:**

- **One author for test and code.** Beck: "We must write our own tests, because we can't wait 20 times per day for
  someone else to write a test." A model does not wait, so the test and the code have two writers. This is the
  first end.
- **Starting over.** Beck's Do Over throws the code away. Here nothing committed is thrown away or rewritten: a
  wrong test is a red taken again after an amendment, the first red left in the log, and a slip is a new commit.
- **A way of writing tests.** Kinds of test, test doubles, mocking, assertions and coverage targets are a project's,
  in its testing configuration. The core has none.

**From beside TDD:**

- **The sentence is the name.** A test's name is its claim, a sentence, after Dan North's "Test method names should
  be sentences" [17]. It is by that name that the code writer is sent the test and finds it in its own run.
- **The tracer bullet.** A project's first unit is the least that walks end to end; later units widen it. The word
  is Hunt and Thomas's [15]. Freeman and Pryce call it a walking skeleton [6], a term of Alistair Cockburn's.

### Previous work

Test-driven development with a language model is already practised, and most of what this method does has been
built or described before. This section says where. It compares workflows on the four ends above: who writes the
test and the code, what keeps the order, where the human acts, and what the workflow depends on. It compares no
scores, no results and no models, and what a source measured is left out. The research papers on the subject are
not compared here. The sources are what an engineer can install or read: skills and plugins, the guidance of two
vendors, and practitioners' writing, each read at its own text on 2026-11-17. These tools change by the month, so
each reference gives the commit or the date read. A claim of "none" below is about these sources.

Birgitta Böckeler names three ways the cycle is run with a model: a human writes the tests, a human reviews each
failing test before the code is written, or the whole cycle runs inside the agent's loop [18]. Most of the sources
are of the third kind:

| the work             | written by       | the order is kept by     | tests run by     | what is kept             | the human acts at    |
|----------------------|------------------|--------------------------|------------------|--------------------------|----------------------|
| tdd-forward          | two writers      | the keeper, at commit    | the two writers  | a commit a step, red too | the brief; the gate  |
| Beck's prompt [19]   | one agent        | a prompt and the human   | the agent        | commits on green         | "go", for each test  |
| superpowers [20]     | one agent a task | a prompt                 | the agent        | a commit a task          | the design; a merge  |
| Pocock's skill [21]  | one agent        | a prompt                 | the agent        | nothing of the order     | the seams, first     |
| Cursor's steps [22]  | one agent        | prompts and the human    | the agent        | two commits: tests, code | both commits         |
| Conductor [23]       | one agent        | a workflow file          | the agent        | a commit a task, a note  | each phase, by hand  |
| subagents [24, 25]   | one per phase    | a skill's text           | each subagent    | nothing                  | the start            |
| Kalinin's skill [26] | one per phase    | a skill's text, a script | the orchestrator | a state file, removed    | the slices; each red |
| TDD Guard [27, 28]   | one agent        | a hook; a model judges   | the agent        | nothing                  | may overrule it      |
| Task Master [29]     | one agent        | a state machine, in code | the agent        | a commit a subtask       | the end              |

- **One agent and a prompt.** This is most of the practice: Kent Beck's own system prompt [19], superpowers [20],
  Matt Pocock's skill [21], Cursor's five steps [22], Conductor's workflow file [23], and Simon Willison's shorter
  "Use red/green TDD" [10]. One agent writes the test, runs it, sees it fail and writes the code. So the agent's
  own account is all there is to say that the red happened. superpowers has it written into the task's report as
  "TDD Evidence" and tells its reviewer: "Do not re-run the suite to confirm their report." Where the order
  holds, a person holds it. Beck says "go" for each test of a list and watches for "cheating, for example by
  disabling or deleting tests". Pocock's documentation says: "If strict adherence matters for a particular slice,
  watch the run rather than trusting the skill to enforce it."
- **Separate writers.** Alexander Opalic's post [24], the tdd-pack [25] and Gleb Kalinin's skill [26] give the test
  and the code to separate subagents, and for this method's reason: "LLMs that see both the spec and the
  implementation tend to write tests that match the implementation, not the intent" [25]. Kalinin's implementer is
  not sent the specification, and his subagents return text that the orchestrating session writes to the files and
  runs. In all three the order is kept by a skill's text, which the orchestrating model reads, and nothing is
  committed. The tdd-pack calls its separation "honor-system enforcement". This method's is the same in kind: what
  each writer is sent, not what it can read.
- **A command-line tool at each step.** TDD Guard and Probity, which succeeds it [27, 28], put a hook before every
  file write. A second model reads the pending edit and the session's recent test runs, and blocks the write or
  lets it through. One agent still writes both the test and the code, a person can overrule the judge, and
  nothing is kept. Task Master's autopilot [29] is a state machine in code: red, green, commit. It checks the
  counts of passed and failed tests that the agent reports to it, and it makes the commit after the green. Forge
  [30] lists gates that are near to this keeper's invariants: a red that changes test files only and leaves one
  failing test, and a green that leaves those test files unchanged. It says of itself that it builds a prompt and
  "does not yet implement every deterministic gate as executable code".
- **No order inside the loop.** Claude Code's own guidance [31] prescribes no test-first procedure. It asks that
  the agent be given a check it can run. For a run left alone it asks for something that says what done is, and
  "a failing test it has to turn green" is among those it names. Böckeler has "stopped telling my coding agents
  to write tests first" [18]. Matteo Vaccari moves the tests into data files that a person can read and can
  protect from the agent, "a way to do test-first, with larger steps" [32].
- **Specification first.** GitHub's Spec Kit [33] says in its task template that "Tests are OPTIONAL", and that
  where they are asked for they "MUST be written and FAIL before implementation". BMAD's developer agent [34]
  carries "Red, green, refactor — in that order" as a principle of its role. Its build checks the work
  afterwards, in three ways: by the plan's commands, by a test for each row of the plan's matrix, and by a review.

**What is this method's own, against these sources:**

- **Each run is seen by a second writer, and the keeper commits on what is in the tree.** In every row of the
  table a model runs the test, and here too. What differs is who sees the run. The code writer runs the test
  writer's test and sees it fail before it writes, and the test writer runs everything that stands before its
  next test, so no writer's account of its own run stands alone. And the keeper takes no writer's report: it
  reads the head and the tree, which test files a step changed, and commits or aborts on that. Of the two
  command-line tools that keep an order, one has a model for its judge [27, 28] and the other checks numbers the
  agent reports to it [29]. Forge lists the same two checks on the test files among its gates and builds a
  prompt [30].
- **The red is in the log.** Every source that commits does so on green: Beck's prompt, which commits only when
  "ALL tests are passing" [19], his TCR skill, which reverts a red [35], superpowers, Conductor and Task Master.
  Forge makes a red checkpoint and squashes it [30]. Cursor's steps alone keep a commit of the tests before the
  code, made on the person's judgment for all the tests at once [22]. Here each red is a commit of its own, made
  by the keeper.
- **The fake and the move are written down.** superpowers comes nearest to the fake: before a test its writer is
  to "Name the production change that would make this test fail" [20]. No source records how a green was reached.
- **A keeper that knows no test framework.** The prompts name no language and run wherever their harness does.
  The command-line tools know more: TDD Guard needs a reporter for each test framework [27], Kalinin's script
  reads the output of seven [26], Task Master asks for one configured [29]. Probity reads the session instead and
  so "works with any language and test runner that your agent can work with", with a model as its judge [28].
  Here the keeper runs nothing and reads two lines, where a project's tests are.

**What these sources have that this method has not:**

- **More than one harness.** tdd-forward runs on Claude Code alone. superpowers' README lists fifteen harnesses
  [20], and Probity works with three [28].
- **Less to set up.** A skill is one install into the session the engineer already has. This method needs a
  binary built, a testing configuration written, and three sessions on one checkout.
- **A command-line tool that reads a run.** TDD Guard and Probity read the session's test runs [27, 28], and Task
  Master the counts reported to it [29]. Here the keeper reads no run: that a red failed and a green passes is
  two writers' word.
- **A judge of why a test failed.** TDD Guard's rules ask their model whether a test fails "for the RIGHT reason
  (not syntax/import errors)" [27]. Here the two writers see why, each in its own run, and no third judge does.

**What the practice says of the purpose:**

- **For it.** The authors of the prompts say that a prompt does not hold the order. To the complaint that his
  skill "wrote the implementation before the test", Pocock's documentation answers: "It happens." and "No
  instruction makes an agent comply 100% of the time" [21]. Böckeler: "agents often write the implementation first
  and generate tests after, skip confirming the red step, or over-implement ahead of the current test so the next
  one passes without ever going red" [18]. Claude Code's guidance says that whether the model follows a written
  line "is still Claude's call", and: "If something has to happen every time, make it a hook, a deny rule, or a
  managed setting." [31] And of a red seen only by the agent that wrote the test, Böckeler: it "tells you the agent
  ran it and saw failure, not that the failure was for the right reason" [18].
- **Against it.** Böckeler asks what is left of test-first when one agent does both: it "can write a test the same
  instant it plans an implementation. Without a human checkpoint between the two, is there really any purpose left
  to writing the test first?" [18] This method's answer is the second writer, which her three ways do not have.
  She also holds that the cycle's instructions "actively work against" a design made whole before the code. Here
  the design is settled in the brief. So that objection falls on a practice this method leaves out: design found
  through the tests. Her wider conclusion does not: "being overly specific about how we want a model to do
  something is not a sustainable approach" stands against any fixed order, this one included. She rests it on an
  experiment of her own, whose figures this section leaves out by its rule. The vendor's guidance leans the same
  way for written rules in general: "Most of the time, you want Claude to decide." [31] And Pocock took the
  refactor out of his loop "because agents almost never performed it" [21].

tdd-forward has no evaluation of its own. If its record is not what you need, the nearer choices are superpowers
[20] when a prompt is enough or the harness is not Claude Code; Probity [28] when one agent should work in one
session and be stopped at each write; Kalinin's skill [26] when separate writers are wanted without a keeper;
and Task Master [29] when a command-line tool should make the commits and the agent's report of its tests is
trusted.

## The repository

### Licence

Apache-2.0, in `LICENSE`.

### References

**Test-driven development:**

1. Kent Beck, *Test-Driven Development: By Example*, Addison-Wesley, 2002.
2. Kent Beck, "Canon TDD", 2023. https://tidyfirst.substack.com/p/canon-tdd
3. Martin Fowler, "Test Driven Development". https://martinfowler.com/bliki/TestDrivenDevelopment.html
4. James Shore, *The Art of Agile Development*, second edition, the chapter "Test-Driven Development".
   https://www.jamesshore.com/v2/books/aoad2/test-driven_development
5. Robert C. Martin, "The Cycles of TDD", 2014. https://blog.cleancoder.com/uncle-bob/2014/12/17/TheCyclesOfTDD.html
6. Steve Freeman and Nat Pryce, *Growing Object-Oriented Software, Guided by Tests*, Addison-Wesley, 2009.
   http://www.growing-object-oriented-software.com/figures.html
7. Birgitta Böckeler and Nina Siessegger, "On Pair Programming", 2020.
   https://martinfowler.com/articles/on-pair-programming.html
8. Bill Wake, "TDD, TCR, and Frequent Commits". https://xp123.com/tdd-tcr-commits/
9. Tim Ottinger, "What's this about Micro-commits?".
   https://www.industriallogic.com/blog/whats-this-about-micro-commits/
10. Simon Willison, "Red/green TDD", in *Agentic Engineering Patterns*, 2026.
    https://simonwillison.net/guides/agentic-engineering-patterns/red-green-tdd/
11. Wikipedia, "Test-driven development". https://en.wikipedia.org/wiki/Test-driven_development

**Who judges a test:**

12. Earl T. Barr, Mark Harman, Phil McMinn, Muzammil Shahbaz and Shin Yoo, "The Oracle Problem in Software
    Testing: A Survey", *IEEE Transactions on Software Engineering* 41(5), 2015.
    https://discovery.ucl.ac.uk/id/eprint/1471263/

**The frame of the commit:**

13. Wikipedia, "Transactional memory", the section "Software transactional memory", after Herlihy and Moss, and
    Shavit and Touitou, 1995. https://en.wikipedia.org/wiki/Transactional_memory
14. Wikipedia, "Optimistic concurrency control", after H. T. Kung and John T. Robinson, "On Optimistic Methods for
    Concurrency Control", *ACM Transactions on Database Systems* 6(2), 1981.
    https://en.wikipedia.org/wiki/Optimistic_concurrency_control

**Others:**

15. Andrew Hunt and David Thomas, *The Pragmatic Programmer*, Addison-Wesley, 1999, the section "Tracer Bullets" in
    the chapter "A Pragmatic Approach".
16. Matt Pocock, a skill of his repository for questioning a person about a plan,
    https://github.com/mattpocock/skills, read on 2026-11-07 and again on 2026-11-18 at commit `7739eae`, when the
    practice of the dialogue began here. Since 2026-12-05 no text of this repository derives from it.
17. Dan North, "Introducing BDD", 2006. https://dannorth.net/blog/introducing-bdd/

**Test-driven development with a language model, in practice, each as read on 2026-11-17:**

18. Birgitta Böckeler, "TDD inside the agent loop - theater or actual value?", in the series *Exploring Gen AI*, as
    modified on 10 August 2026. https://martinfowler.com/articles/exploring-gen-ai/tdd-in-the-agent-loop.html
19. Kent Beck, "Augmented Coding: Beyond the Vibes", 25 June 2025, with its appendix "System Prompt".
    https://newsletter.kentbeck.com/p/augmented-coding-beyond-the-vibes
20. Jesse Vincent and Prime Radiant, superpowers, the skills `test-driven-development`,
    `subagent-driven-development` and `writing-plans`, at commit `22f0b46`. https://github.com/obra/superpowers
21. Matt Pocock, the `tdd` skill and its documentation, `docs/engineering/tdd.md`, at commit `5863806`.
    https://github.com/mattpocock/skills
22. Cursor, "Developing features", the section "Test-driven development with agents".
    https://cursor.com/learn/creating-features
23. Conductor, the workflow template `skills/conductor-setup/assets/workflow.md`, at commit `6e8f9a8`.
    https://github.com/gemini-cli-extensions/conductor
24. Alexander Opalic, "A Claude Code TDD Skill: Forcing Red-Green-Refactor Discipline", 30 November 2025.
    https://alexop.dev/posts/custom-tdd-workflow-claude-code-vue/
25. s-hiraoku, claude-harnesses, the plugin `tdd-pack`, at commit `9c72952`.
    https://github.com/s-hiraoku/claude-harnesses
26. Gleb Kalinin, claude-skills, the skill `tdd`, at commit `4d37d3b`. https://github.com/glebis/claude-skills
27. Nizar Selander, TDD Guard, at commit `ffb7026`. https://github.com/nizos/tdd-guard
28. Nizar Selander, Probity, the rule `enforceTdd`, at commit `eeac421`. https://github.com/nizos/probity
29. Task Master, "AI Agent Integration Guide", its TDD workflow.
    https://docs.task-master.dev/tdd-workflow/ai-agent-integration
30. Forge, the npm package `@ai-local/tdd`, version 4.7.3, its README and `docs/deterministic-gates.md`.
    https://cdn.jsdelivr.net/npm/@ai-local/tdd@4.7.3/README.md
31. Anthropic, "Best practices for Claude Code", in the Claude Code documentation.
    https://code.claude.com/docs/en/best-practices
32. Matteo Vaccari, "Tests as data", 11 November 2026. https://martinfowler.com/articles/tests-as-data.html
33. GitHub, Spec Kit, `templates/tasks-template.md`, at commit `e210504`. https://github.com/github/spec-kit
34. BMAD Method, the skills `bmad-agent-dev` and `bmad-build`, at commit `e435a22`.
    https://github.com/bmad-code-org/BMAD-METHOD
35. Kent Beck, TCRSkill, the rule `.cursor/rules/tcr-always.mdc`, at commit `0132ef2`.
    https://github.com/KentBeck/TCRSkill

**The word harness, each as read on 2026-11-29:**

36. Anthropic, "How Claude Code works", in the Claude Code documentation, the section "The agentic loop".
    https://code.claude.com/docs/en/how-claude-code-works
37. Anthropic, "Demystifying evals for AI agents", 9 January 2026.
    https://www.anthropic.com/engineering/demystifying-evals-for-ai-agents
38. Anthropic, "Scaling Managed Agents with stable interfaces", 8 April 2026.
    https://www.anthropic.com/engineering/managed-agents
