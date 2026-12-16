---
name: tdd-forward-init
description: Prepare a folder as a project under tdd-forward, from the core's templates, each step a records commit, ending with the word to restart the session and fill the testing configuration first. A new folder has no project skill yet, so there the session reads this file by its path in the copy, harness/core/skills/tdd-forward-init/SKILL.md, on the human's word to follow it. Use it too when the human says "install tdd-forward", "set this project up for tdd-forward" or "init tdd-forward".
---

# tdd-forward-init — a new project under the method

*A new project is a new folder with a session opened in it, and this skill prepares it. It writes nothing the
human has to decide: the licence, the dependencies' pins, the testing configuration's answers and every design
decision are theirs.*

## The steps, each a records commit, `refactor: … (green)`

*How this file is reached.* A new folder has no skill yet. The human tells the session to run `git init -b main`
where the folder is no git repository, to clone the core into `harness/core`, to remove the clone's `.git`, and to
follow this file there. The command is in the human's sentence because this file is read only after it: a plain
`git init` names the branch by the machine's configuration. So the repository and the copy stand before step 1,
the copy not yet committed.

1. **The repository.** `git init -b main` where there is none, and a README of one paragraph from the human's
   words, committed alone, `git add README.md` and then `git commit README.md`: the copy in `harness/core` waits for
   step 2's commit.
2. **The core.** `git clone --depth 1 <tdd-forward's repository> harness/core` where the copy is not made yet,
   and the folder `harness/core/.git` removed, so that the core is plain files the project's git tracks; its
   file `PIN` names the release. Left in, the clone's `.git` makes git track the folder as a link and none of
   its files. The binary is built outside the copy: `cargo build --release --manifest-path
   harness/core/Cargo.toml --target-dir target`, giving `target/release/tdd-forward`. Then `.gitignore` from
   `harness/core/templates/gitignore`, the language's tool folder filled in.
3. **The four folders**, from `harness/core/templates/`: `harness/project/context/structure.md`, `may-read.md`
   and `guidelines.md`, the last deleted later where the project wants no rules of its language;
   `harness/project/environment/environment.md` and `instance.local.md`, gitignored, with this host's values;
   `harness/project/testing/configuration.md`, placed with its seven questions unanswered, since the fresh session
   fills it first; `harness/project/budget/README.md`; and `harness/core-ext/README.md` with the date and the
   release, the commit in `harness/core/PIN`.
   Each template's angle brackets are filled from the human's answers or left for the dialogues, never invented.
4. **The project's own records**, from their outlines in the templates: `CLAUDE.md`, from
   `templates/project-CLAUDE.md`, with the project's name and language, its release and its sections "Working with
   the Human" and "Compact Instructions";
   `harness/project/planning/next-action.md`, the plan; `diary.md` and the facts file beside it, in
   `harness/project/planning/`, their heads, the facts file named as the human wants; `.claude/commands/onwards.md`
   and `handover.md`.
5. **The texts into `.claude/`**, by hand: for each skill of the core, `ln -s ../../harness/core/skills/<name>
   .claude/skills/<name>`, `tdd-forward`, `dialogue`, `test-list` and `tdd-forward-init`; for each role text, `cp
   harness/core/agents/<role>.md .claude/agents/<role>.md`, `test-writer` and `code-writer`; an entry of the same name
   in `harness/core-ext/` linked or copied in the core's place, the precedence the human's; and the settings file,
   `cp harness/core/templates/settings.json .claude/settings.json` where the project has none, its two
   entries added to the project's own file where it has one; the outputs committed, so that a teammate who clones
   needs no run. Run again when a newer release is taken, on the human's word, by the human or by the coordinator:
   the folder `harness/core` is removed and the copy of step 2 made again, the binary built again, a link whose
   skill the core no longer holds removed, and the sessions opened anew after it, since a session open across it
   keeps the texts and the list of skills it had. A change made directly in `harness/core` is overridden by
   it, and the human is told so before the folder is removed: what is the project's own of the method lives in
   `harness/core-ext/`, and a change to the core's files is contributed upstream. The settings file gives each
   session's terminal a status line under the prompt, the session's role and the tokens in its context of the window's size, since a session
   cannot tell its own context's size and the human reads it there; the line needs `jq` on the host and stays blank
   until the folder is trusted. Its other entry, `"idleCompaction": false`, turns off the runtime's idle
   compaction: left on, Claude Code replaces by a summary, by itself, the context of a session of more than
   200,000 tokens left idle for about an hour, and a session of the loop waits on another's step for as long. The
   template of a project's `CLAUDE.md` is not named so where it lies, since Claude Code loads a `CLAUDE.md` it
   finds in any folder a session reads in.
6. **The restart.** Say that an agent definition registers only in a session started after it is copied; that the
   session should end with `/handover` and reopen as `claude --permission-mode bypassPermissions`, with
   `/onwards`, the new session being the coordinator; that it fills the testing configuration first, by the
   dialogue skill with the template's four sections as what it covers, the seven questions in order, the answers to
   the first, fifth and sixth into the environment's definition and its instance file; that one question follows
   the seven, whether rules of the language or of an architecture are to bind the writers, its answer the file
   `harness/project/context/guidelines.md`, filled from the sources' own text or deleted; that the design's
   source is asked next, rule 5 of `CLAUDE.md`, one open question, what the project follows and by what
   criterion a unit may leave it, written in the human's words and never worded by the session; that the first
   unit's dialogue follows, the tracer bullet; and that the human opens the two writers when a unit's brief is approved
   and quits them after its merge, each in a terminal of its own in the project's folder, in the coordinator's mode and
   with the deny rule that keeps a writer from `git`:
   `claude --agent test-writer --name test-writer --permission-mode bypassPermissions --disallowedTools "Bash(git *)"`
   `claude --agent code-writer --name code-writer --permission-mode bypassPermissions --disallowedTools "Bash(git *)"`
   and, where the project keeps its tests in files of their own, those files denied to the code writer, as
   `"Edit(tests/**)"`. One mode for all three, since Claude Code holds a message between sessions of two
   different modes until the human approves it. `claude --dangerously-skip-permissions` is the same mode under
   its other spelling.

## What this skill never does

- Never chooses a licence, pins a dependency, writes a design decision, a line of the structure's parts or an answer
  of the testing configuration.
- Never pushes, never creates a remote, never changes a visibility.
- Never edits `harness/core/`.
