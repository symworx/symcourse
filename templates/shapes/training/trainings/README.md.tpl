# Tasks

Each directory is one task.

| Path | Contents |
|:--|:--|
| `brief.md` | What the learner sees |
| `workspace/` | Files the learner changes |
| `check.yaml` | How done is decided |
| `check/rubric.md` | Criteria, when the check is a rubric |
| `author/` | Notes and a sample. Omitted from `symcourse train export --learner` |

Add a task from the pack root:

```bash
symcourse train add <slug> --title "Task title"
```

`symcourse train check` runs command checks and lists rubric tasks for a person. A rubric is not a score.
