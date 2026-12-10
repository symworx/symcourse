# Tasks

Each directory is one task.

| Path | Contents |
|:--|:--|
| `brief.md` | What the learner sees |
| `workspace/` | Tracked `instructions.md`, listed in `.gitkeep`. The learner creates the working file. That file is gitignored |
| `check.yaml` | How done is decided |
| `check/rubric.md` | Criteria, when the check is a rubric |
| `solutions/` | Optional sample, in the same shape as `workspace/`. Omitted unless export uses `--with-solutions` |
| `author/` | Facilitator notes. Omitted from `symcourse train export --learner` |

Add a task from the pack root:

```bash
symcourse train add-module --title "Task title" --file response.md
symcourse train add-module --title "Task title" --file greet.py --solutions
```

`symcourse train check` runs command checks and lists rubric tasks for a person. A rubric is not a score.
