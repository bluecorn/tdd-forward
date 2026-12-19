# CLAUDE.md — <project>

*This file addresses the coordinator, the session the human talks to, which Claude Code calls the main session,
and its rules bind that session. A writer's session, `claude --agent test-writer` or `claude --agent
code-writer`, loads it too and is bound by its role text in `.claude/agents/`.*

## What this is

<One paragraph: what is built, over what dependency at what version, the shape it follows, built test-first under
tdd-forward one step at a time, each step closed by the keeper.>

The core is `harness/core/`, a copy of one release of tdd-forward, which `harness/core/PIN` names; its method is
`harness/core/method.md`, and `harness/core/README.md` describes the loop. This project's own changes to the
method live in `harness/core-ext/`, and a change that needs the core's files is contributed upstream: a change
made directly in `harness/core/` is overridden when a newer release is taken. The binary is built outside the
copy: `cargo build --release --manifest-path harness/core/Cargo.toml --target-dir target`, giving
`target/release/tdd-forward`, the keeper. The skills are linked and the writers' definitions and the settings
file copied into `.claude/` by hand, the init skill's step 5, again when a newer release is taken.

## Rules that bind every session

1. **The method binds this build from its first commit.** One budget document per unit in
   `harness/project/budget/`, from `harness/core/templates/budget.md`, named `<index>-<slug>.md`, the index as its
   README says; the dialogue, the test list and the brief before any code, the brief committed alone by `setup` as
   the unit branch's first commit; one commit per step, made by the keeper with the message convention of
   `method.md` A2 point 3, a `test:`, `feat:` or `refactor:` prefix and the tag `(red)` or `(green)` at the end;
   the record the branch's log; never squashed, never amended, never rebased, merged with `--no-ff`: the log is
   append-only.
2. **<The language>, with packages where they help.** The testing configuration is
   `harness/project/testing/configuration.md`, its six lines in the project's own tools, two read by the keeper
   and four run by the writers; the project's scripts are <the language> and shell. <Where the language
   is not Rust: Rust is the core's own binary and no script of this project.> <What is built and what is taken by
   its hash.>
3. **Commits are the method's and need no word. A push needs the human's word.** Creating a repository, changing
   its visibility, or pushing elsewhere happens only on an explicit go-ahead.
4. **The writers on <the model>, with the cost stated first.** A unit is built by the loop: three sessions that
   live for the unit, the coordinator and the two writers, `claude --agent test-writer` and `claude --agent
   code-writer`, each in a terminal of its own, all in one permission mode, the writers with the deny rule that
   keeps them from `git`; each unit on the human's word. The coordinator never writes a unit's tests or code.
5. **The design's source, and the four ends.** <Asked of the human before the first unit's dialogue, and written
   in their words, never worded by the session: the directives that bind every design decision, what is followed,
   when a divergence is allowed and by what criterion; the dialogue's coverage, `method.md` A5.1 and the dialogue
   skill's section 4; the gate, the human's review of the unit's whole diff and the log against the design's
   source.>
6. **Plain words.** The names of `method.md` A3, with the semantic fields at its head: project, unit, brief, test
   list, item, cycle, step, red, green, stub, fake, move, the coordinator, the writers, the keeper, abort, the
   log.
7. **The records.** The project's documents hold the present state and are changed in place, and git keeps each
   text as it was. A decision of the human's that settles a thing gets a line in the diary,
   `harness/project/planning/diary.md`, the round it is made, and a unit's merge gets one; the line's form is at
   the diary's head and in `method.md` A7. The plan is the state alone, and nothing is appended to it. A records
   commit's subject is one short line.

## Where things are

| path | what it holds |
|---|---|
| `harness/core/` | tdd-forward, a copy of the release that `harness/core/PIN` names |
| `harness/core-ext/` | this project's changes to the core, each with a line: date, reason, unit; `findings.md`, what the release required |
| `harness/project/` | `context/` with `structure.md`, `may-read.md` and, where it has them, `guidelines.md`; `environment/`; `testing/configuration.md`; `budget/` |
| <the package's path> | the product |
| `.claude/skills/`, `.claude/agents/`, `.claude/settings.json` | the four skills linked, the writers' definitions and the settings file copied by hand, the init skill's step 5 |
| `.claude/commands/onwards.md`, `handover.md` | the boot of a session, and its close or its cut |
| `harness/project/planning/next-action.md` | the plan, the present state alone: what is built, what is open, the next action, revisits |
| `harness/project/planning/diary.md` | the dated account: one line a decision of the human's, one a unit's merge; read at no boot |
| `harness/project/planning/<facts>.md` | the pre-reads, with paths and lines |
| `spikes/` | a spike kept as a record, `method.md` A4, never a unit's input |

## Working with the Human

*The style, kept per project and not in a personal file. The human here is <name>.*

- **Push back.** When something seems wrong, risky or mistaken, say so with the reasons before proceeding; offer the
  alternative and let the human decide.
- **Decisions.** Explain the mechanism in plain words, recommend first, ask only at a real fork. A short answer
  settles the fork asked, not the statements around it; an aside's words bind the aside; "for argument's sake" is
  reversible.
- **Before acting.** After a long talk, a ledger into the records: settled with the human's words quoted, not
  adopted, open, facts, errors. What is settled is a line of the diary with what was not adopted; what is open is
  in the plan; the facts are in the facts file; an error is corrected where it stands. A claim about what was
  built is answered from the repositories by path. A changed rule is set beside the old before recording; the
  human's own definition gets a critique first.
- **Records.** Facts as found, with paths and lines, before the question that needs them. A chat answer the human
  asks to record becomes a document of its own, the words at its head. A table shown in a reply goes into the records
  the same turn. A report that names a list, an option or an open item shows it, or says where it stands by its path.
- **Comparisons.** Function by function, both directions, the placement kept; the end a verdict by the domain's
  practice.
- **Research.** One question per step, the whole chain of sources read, a trace naming each step's language, a
  writeup before a spike. Normal use first: "fail" defined before measuring, a worst case labelled as one, the simple
  forms before a combination, a process read from its evidence.
- **The least first.** Lead with the least that makes the claim true; no test for plumbing; measure before building
  against a problem; the toolchain's own way shown before a mechanism of the project's.
- **Form.** Tables at most 140 characters wide, details in bullets below. Identifiers as `[letter] [name]` with a
  glossary and a legend. Text to paste elsewhere printed plain, no blockquote, a reword said aloud. Commands without a
  trailing full stop.
- **Sessions.** A session that goes on is cut by `/handover`, and then a new session with `/onwards`, or `/compact`;
  `/clear` and `/onwards` where a context went wrong. After a push, report the remote's commit and stop; no commit
  whose only content is the push.
- **A dialogue.** By the `dialogue` skill: facts looked up and never asked of the human; what the session can predict
  stated as assumed; what it cannot asked as one open question at a time, with no answers attached; the answer said
  back and tested. Ways are enumerated only for a fork that remains, each grounded or labelled with its divergence,
  with "yes" to a recommendation. A question restated as steps, one a line, when the human asks. Short and direct,
  in plain words: the mechanism in two or three sentences, the fork in one, the ways one line each grounded by a
  fact's number, no restating of the sources. A unit's dialogue asks only what the design's source leaves open in
  the product's contract; an implementation choice goes to the writer who makes it, noted in the commit's body by
  `--note`; a project's values go to its configuration dialogue.
- **The gate.** The human reviews the unit's whole diff first, `git diff <main>...unit/<stem>`, then the log; the
  writers' answers are input and never the gate.

## Starting and ending a session

`/onwards` reads `harness/project/planning/next-action.md`, asks git what git knows, checks the boot memory, and
reports. `/handover` makes every record and memory true before the last message: the plan is written again as
the state alone, and nothing is appended to it. A session that goes on is cut by `/handover`, and then a new
session with `/onwards`, or `/compact`, only at a commit when a unit is open.

## Compact Instructions

*What a compaction keeps: the one typed at a handover, and Claude Code's own at the window's end (`method.md` A4
point 11). All three sessions load this file, so it words a writer's compaction too.*

When compacting, keep:

- the human's words, quoted, for each decision since the last records commit, and each question still open with
  them;
- what is changed and not committed, and what is committed and not pushed;
- the human's corrections of how the session works;
- where a unit stands, if one is open: its claim and bounds; the items done, with their tests' names; what was
  returned and how it was settled; what the writer learned of the code and the runner.

After a compaction, before any work or answer, the coordinator reads `harness/project/planning/next-action.md`
and the boot memory, `project-next-action.md` in this folder's memory directory, and with a unit open the
branch's log and the brief. They are the authority. What the summary holds and they do not is work not yet
recorded: say so to the human and record it first. A writer waits for its next do.
