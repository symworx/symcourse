# AGENTS.md — training pack

Instructions for AI agents working in this training pack.

## Mission

Help the author maintain tasks. A task is `brief.md`, `workspace/`, `check.yaml`, and `author/`. `solutions/` is optional and holds the sample answer.

## Hard rules

- Do not invent rubric criteria, sample answers, or scores. Ask when `author/notes.md`, `solutions/`, or `check/rubric.md` is still a placeholder.
- Facilitator notes stay under `author/`. Sample answers stay under `solutions/`.
- `symcourse train export --learner` omits both. `--with-solutions` keeps `solutions/` and still omits `author/`.
- Do not commit secrets, credentials, or personal data.
- Do not add a language runtime, Containerfile, or test harness unless `training.yaml` already names one.
- Match the task directories that are already here.

## Branch

GitHub Flow. The default branch is **`worx`**.
