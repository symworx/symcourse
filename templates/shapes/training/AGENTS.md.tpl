# AGENTS.md — training pack

Instructions for AI agents working in this training pack.

## Mission

Help the author maintain tasks. A task is `brief.md`, `workspace/`, and `check.yaml`. `solutions/` is optional and holds the sample answer. The task text for a module is `workspace/instructions.md`.

## Hard rules

- Do not invent rubric criteria, sample answers, or scores. Ask when `solutions/` or `check/rubric.md` is still a placeholder.
- Sample answers stay under `solutions/`.
- `symcourse train export --learner` omits `solutions/`. `--with-solutions` keeps them.
- Do not commit secrets, credentials, or personal data.
- Do not add a language runtime, Containerfile, or test harness unless `training.yaml` already names one.
- Match the task directories that are already here.
- `workspace/.gitkeep` lists the tracked files. The learner creates the working file named in `instructions.md`. That file is gitignored.

## Branch

GitHub Flow. The default branch is **`worx`**.
