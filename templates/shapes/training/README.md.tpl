# __PACK_TITLE__

A training pack. Each task has a brief, a workspace, and a check.

Open [trainings/](trainings/). From this directory:

```bash
symcourse train check
```

```bash
__CLONE_SNIPPET__
cd __PACK_NAME__
```

## Authors

Add the next module with `symcourse train add-module --title "..." --file greet.py`.
`--solutions` writes an empty `solutions/greet.py`. The learner creates the working file.
`symcourse train add <slug>` still writes a rubric task with `workspace/response.md`.

`author/` holds facilitator notes. `solutions/` holds the sample answer when you wrote one. Share a learner copy with:

```bash
symcourse train export --learner <dir>
symcourse train export --learner <dir> --with-solutions
```

The first copy omits every `author/` directory and every `solutions/` directory. The second keeps `solutions/` and still omits `author/`.

## Repository map

| Path | Contents |
|:--|:--|
| `training.yaml` | Pack name, runtime, and task list |
| `trainings/<slug>/brief.md` | What the learner sees |
| `trainings/<slug>/workspace/` | Tracked `instructions.md`. The learner creates the working file. That file is gitignored |
| `trainings/<slug>/check.yaml` | How done is decided |
| `trainings/<slug>/solutions/` | Optional sample. Kept only with `--with-solutions` |
| `trainings/<slug>/author/` | Facilitator notes. Omitted from a learner export |

## Modules

| Module | Title | Check | Learner file |
|:--|:--|:--|:--|
<!-- symcourse modules -->

