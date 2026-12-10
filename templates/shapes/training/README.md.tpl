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

Add a task with `symcourse train add <slug> --title "..."`.

`author/` holds facilitator notes and samples. Share a learner copy with:

```bash
symcourse train export --learner <dir>
```

That copy omits every `author/` directory.

## Repository map

| Path | Contents |
|:--|:--|
| `training.yaml` | Pack name, runtime, and task list |
| `trainings/<slug>/brief.md` | What the learner sees |
| `trainings/<slug>/workspace/` | Files the learner changes |
| `trainings/<slug>/check.yaml` | How done is decided |
| `trainings/<slug>/author/` | Notes and a sample. Omitted from a learner export |
