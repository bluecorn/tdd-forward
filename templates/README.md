The templates a project is written from at its release, placed by the init skill, `skills/tdd-forward-init`, or by hand,
each with its place in the project (`method.md` A7). Angle brackets are filled from the human's answers or left for
the dialogues, never invented; the testing configuration's are filled first in the fresh session, by its own dialogue.

| template | its place in a project |
|---|---|
| `budget.md` | every budget document, `harness/project/budget/<index>-<slug>.md`, the brief and the acceptance |
| `budget-README.md` | `harness/project/budget/README.md` |
| `context/structure.md`, `context/may-read.md`, `context/guidelines.md` | `harness/project/context/`, the last where the project has rules of its language |
| `environment/environment.md`, `instance.local.md` | `harness/project/environment/`, the instance file gitignored |
| `testing/configuration.md` | `harness/project/testing/configuration.md`, the seven questions at the head of its sections |
| `core-ext-README.md` | `harness/core-ext/README.md` |
| `gitignore` | `.gitignore` |
| `project-CLAUDE.md` | `CLAUDE.md`; named otherwise here, so that no session that reads under `templates/` takes it for instructions |
| `commands/onwards.md`, `commands/handover.md` | `.claude/commands/` |
| `settings.json` | `.claude/settings.json`, committed: the status line, a session's role and context size, needs `jq`; no idle compaction |
| `next-action.md` | `harness/project/planning/next-action.md`, the plan, the present state alone |
| `diary.md` | `harness/project/planning/diary.md`, one line a decision of the human's and one a unit's merge |
| `facts.md` | `harness/project/planning/<facts>.md`, the name the project's |
