---
description: End a session, or cut one that goes on, so that the next context can carry on without the human reviewing this one
---

The human often carries on in the next session without reviewing this one, so a session is not finished until the
repository explains itself. The same steps are the first half of the cut of a session whose context has grown
too long: `/handover`, and then a new session with `/onwards`, or `/compact` in the session that stays. Work
through this, in order, before the last message:

1. **The records agree with the final state.** Re-read every Markdown file this session touched, and the ones
   that describe the plan, `harness/project/planning/next-action.md` and `CLAUDE.md`, not only the last edited.
   Fix statements, cross-references, counts and paths that describe a state that no longer exists. The plan is
   written again as the state alone: what is built, what is open with the human, the next action, the revisits.
   What no longer holds is taken out, and nothing is appended to it, no paragraph for this session and nothing
   git knows, a hash or what is pushed. A decision of the human's that settled a thing has its line in the
   diary, `harness/project/planning/diary.md`, written the round it was made; one that is missing is written
   now, and a handover itself has no line. With a unit open, write nothing in the tree: a handover is made only
   at a commit, the unit's record is its branch's log, its state is found again from that log and the brief, and
   what the next context needs goes into the boot memory alone: the unit's branch, the last step committed and
   the step that is next, since a new session has nothing else of the loop.
2. **The memories are current and come from this session only.** Rewrite the boot memory, `project-next-action.md`,
   whole, never by appending. Update or delete every other memory that went stale. Write a new memory for a
   preference or a decision that the repository does not record. The index line for the boot memory stays first in
   `MEMORY.md` and says the next action.
3. **The next action is findable in two places that agree:** `harness/project/planning/next-action.md` and the
   boot memory.
4. **Nothing is left running.** Every instance this session started is stopped by its PID and verified, the
   person's own processes included, and the scratch folders are named or removed.
5. **Nothing uncommitted is left unexplained.** Commit by the rules of this repository, staging explicit paths, and
   push only on the human's word. What stays uncommitted is named in the last message with the reason. With a unit
   open nothing is committed here: the checkout is the unit's.
6. **The last message stands on its own:** what was done, the repository's state with its last commit and whether
   it is pushed, what waits on the human, and the next action. No plan this session will not carry out.
7. **The session ends** only after the human has read that message, or has said they will not. Where the session
   is kept, it goes on after their `/compact`.

$ARGUMENTS
