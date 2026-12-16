---
description: Pick the project up from where it was left and carry on with the next action
---

Carry on with this repository from its current state. Work through this before anything else:

1. **Read `harness/project/planning/next-action.md`**, the plan. It holds the present state alone: what is built,
   what is open with the human, the next action and the revisits.
2. **Ask git what git knows**, which the plan does not repeat: `git status -sb`, for the branch, what is
   uncommitted and how far the branch is from its remote; `git log --oneline origin/<main>..<main>`, for what is
   not pushed.
3. **Read `CLAUDE.md`** for what this project is and the rules that bind every session. `harness/core/method.md`,
   A2 to A5, is read when a unit is about to be opened, and not at every boot: the file is long, and a session
   reads its whole context at each request. Where a unit's branch is open, call the skill `tdd-forward`, which
   has the steps the unit is in the middle of. The diary, `harness/project/planning/diary.md`, is read at no
   boot: it is opened when the human or the work asks how or why a thing was settled, and found there by date
   or by word.
4. **The memory store.** This folder has its own memory directory. If it holds no `project-next-action.md`, create
   one from the sections "Open with the human" and "Next action" of `harness/project/planning/next-action.md`,
   with the frontmatter the memory system asks for, and add its index line first in `MEMORY.md` as "START HERE".
   If it holds one, read it, and if it disagrees with `harness/project/planning/next-action.md`, say so before
   doing anything else: one of them is stale, and which one matters more than the work.
5. **Read the last budget document** in `harness/project/budget/`, if any, for its brief and its acceptance; where a
   unit's branch is open, `git log --oneline <main>..unit/<stem>` says where it stopped.

Then tell the human, in a few plain sentences: what is built, where things stand, what waits on them, and the next
action. Keep it short.

Then **stop**, unless the message after this command says what to do.

$ARGUMENTS
