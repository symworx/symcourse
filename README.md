# symcourse

Scaffold a **course repository**: layout, runtime, and identity. `symcourse train`
scaffolds a **training pack**: a brief, a workspace, and a check for each task.
Agent packs come from [symworx/symkit](https://github.com/symworx/symkit).

The default is **course- and university-agnostic**. Informatics is an
optional overlay (`--preset informatics`), not the product. The stock
department file is MSIA: it selects that overlay and the course-number
prefix `ian`.

## Install

From a clone, `./cli/symcourse` builds the debug binary and runs it. In this checkout the binary reads `catalog.yaml` and `templates/` from the tree.

From this directory, install the binary locally:

```bash
cargo install --locked --path .
```

A published tag installs the same binary. The catalog and templates are embedded at compile time:

```bash
cargo install --locked symcourse
```

`cargo install --locked symcourse` installs the published crate (`v0.1.0` is on crates.io). Later versions publish when a `v*` tag is pushed. Pull requests go to `worx`. See [CONTRIBUTING.md](CONTRIBUTING.md) and [DEVELOPMENT.md](DEVELOPMENT.md#releasing).

## Quick start

```bash
./cli/symcourse list

# any course (no container, LMS-neutral)
./cli/symcourse new bio-101 \
  --course-number "BIO 101" \
  --course-title "Intro Biology"

# Python runtime (uv + Containerfile + devcontainer)
./cli/symcourse new stat-200 \
  --course-number "STAT 200" \
  --course-title "Applied stats" \
  --runtime uv

# Informatics master (course + uv + Canvas / uncg-msia remotes)
./cli/symcourse new ian-6xx \
  --preset informatics \
  --course-number "IAN 6xx" \
  --course-title "Course title"

# same overlay, and only course numbers listed in the department file
./cli/symcourse departments
./cli/symcourse create department
./cli/symcourse edit department
./cli/symcourse new ian-6xx . \
  --course-number "IAN 6xx" \
  --course-title "Course title" \
  --department ~/.local/symcourse/department.yml

# existing directory (fills missing files only):
./cli/symcourse new bio-101 /path/to/bio-101 \
  --course-number "BIO 101" \
  --course-title "Intro Biology"
```

`--course-number` and `--course-title` are required (`--code` and `--title`
are aliases). Existing files are skipped.

## Setup

`symcourse setup` starts by choosing a course or a training pack, then runs
the same commands as the flags above. The department file is offered only
on the course path. Without a terminal it prints those commands and exits.
In a directory that already has `assignments/README.md`, it only asks which
assignment folders to add.

```bash
./cli/symcourse setup
```

Pages, agents, and migration docs stay on their flags.

## Assignment folders

`symcourse new` does not create labs, checkpoints, or a project brief. Add
the ones this course uses. The command reads `assignments/README.md` and
skips a file that is already there. It does not change `docs/projects/`.

```bash
./cli/symcourse add --assignments labs,checkpoints,projects --lms Canvas
./cli/symcourse add --assignments labs /path/to/course
```

| `--assignments` | Writes |
|:--|:--|
| `labs` | `assignments/labs/lab.md` |
| `checkpoints` | `assignments/checkpoints/checkpoint.md` |
| `projects` | `assignments/project/brief.md` |

Copy a checkpoint to `assignments/checkpoints/module-NN.md`, and a lab to a
named file under `assignments/labs/`. `--lms` defaults to `the course LMS`.
`symcourse train add` remains the command that adds a training task.

## Training packs

`symcourse train` does not read a department file and does not install agents.
The default runtime is `none`, so a writing task and a later code task can share
one pack. This slice writes rubric checks. A command check in `check.yaml` still
runs. `symcourse new` rejects shape `training` and preset `writing`.

```bash
./cli/symcourse train new abstract-workshop \
  --title "Abstract workshop" \
  --preset writing

./cli/symcourse train add-module \
  --title "Greet by name" \
  --file greet.py

./cli/symcourse train add-module \
  --title "Say why it compiles" \
  --file response.md \
  --solutions

./cli/symcourse train add revise-abstract \
  --title "Revise the abstract"

./cli/symcourse train check
./cli/symcourse train check --solutions
./cli/symcourse train export --learner ../abstract-workshop-learner
./cli/symcourse train export --learner ../abstract-workshop-answers --with-solutions
```

`train new` writes `README.md`, `CONTRIBUTING.md`, `AGENTS.md`, `.gitignore`,
`training.yaml`, and `trainings/README.md`, then `git init` on the local default branch.
`train add-module` writes the next `trainings/module-NN/` with `brief.md`,
`workspace/instructions.md`, `workspace/.gitkeep`, a rubric `check.yaml` that
names `--file` and `check/rubric.md`. It does not write the
working file. `--solutions` writes an empty `solutions/<file>`. The module title
is recorded in `training.yaml` and in the root `README.md` table. That README
ends with one copyright line and a link to this package. Module files do not.
The workspace gitignore block is rewritten from every `workspace/.gitkeep`.
List another tracked file there and run `symcourse train new` again.

`train add` still writes `trainings/<slug>/` with `brief.md`,
`workspace/response.md`, `check.yaml`, and `check/rubric.md`.
`--solutions` also writes `solutions/response.md`. Existing files are left alone.
`train add` can also run inside a course tree. It adds `trainings/` and
`training.yaml` and does not rewrite course files. `train add-module` skips a
README that is not a training pack.

`solutions/` is optional and holds the sample in the same shape as the files the
learner edits. The task text for a module is `workspace/instructions.md`.
`export --learner` copies the pack and skips every `solutions/` directory and `.git`.
A leftover `author/` directory is skipped too.
`--with-solutions` keeps `solutions/`. `train check --solutions` lays `solutions/`
onto a copy of the workspace and runs command checks there. When `check.yaml`
sets `work:`, a missing learner file prints `create workspace/<file>` and the
command does not run. A rubric task with that file present is listed for a
person. A task with no `solutions/` directory is reported and skipped.

If `symkit` is on `PATH`, `new` then runs:

```bash
symkit install <outdir> --harness teaching --role instructor --docs slos --yes
```

No `--scaffold`. Layout is this tool’s job. If `symkit` is missing, the
course tree is still written and the install command is printed.
`--no-agents` skips the nested install.

`new` writes `migration-docs/README.md` and `migration-docs/.gitkeep`.
Files dropped there stay on this machine. Back them up elsewhere. To track
one file, add its path on its own line in `.gitkeep` and run `new` again.
`--no-migration-docs` skips creating the directory and skips refreshing
those exceptions. It does not delete an existing `migration-docs/`.
The nested `symkit` install is not passed this flag.

## Catalog

`catalog.yaml` is the source of truth. Do not hardcode shape, runtime, or
org ids in the scaffolder.

| Flag | Default | Meaning |
|:--|:--|:--|
| `--shape` | `course` | Folder spine: assignments, lectures, docs, data. `training` is `symcourse train` |
| `--runtime` | `none` | Course: `none` or `uv`. Training: `none` |
| `--org` | `none` | Identity overlay. `informatics` = Canvas, uncg-msia remotes, org release |
| `--preset` | (none) | Named combo; `informatics` = course + uv + informatics. Other flags override |
| `--lms` | `the course LMS` | Substituted as `__LMS__` (org `informatics` sets Canvas unless overridden) |
| `--github-org` | empty | Clone URLs; `informatics` defaults to `uncg-msia` |
| `--with-pages` | off | HTML study hub + Pages workflow |
| `--no-migration-docs` | off | Skip `migration-docs/`. Do not refresh `.gitkeep` exceptions |
| `--department` | (none) | Department file. Checks course numbers. Fills empty org, runtime, LMS, and GitHub org |

Later layers override the same destination: shape → runtime → org → pages.

`symcourse departments` is the menu for `~/.local/symcourse/department.yml`.
In a terminal, the arrow keys move between `new`, `edit`, `delete`, and
`quit`. Enter selects. `q` or Ctrl-C quits. `new` writes that file, and
delete asks again before removing it. Without a terminal it prints the
shortcuts, then exits:

```bash
symcourse create department [file]
symcourse edit department [file]
symcourse delete department [file]
```

`create department` is the shortcut for `new`. With no path it writes
`~/.local/symcourse/department.yml`. A path writes that file instead, or
`department.yml` inside a directory. It does not replace a file that is
already there. `SYMCOURSE_DEPARTMENT` overrides the default path.
`edit department` opens the file in `$VISUAL` or `$EDITOR`.
`delete department` removes that file. None of them change the stock template
in this checkout.
`symcourse new` scaffolds the course and reads this file through
`--department`.

The stock file is MSIA: `org: informatics`, `runtime: uv`, and the course-number
prefix `ian` (`ian-6xx`, `IAN 6xx`). Edit `slug`, `name`, and
`course_numbers` for another department. Clear `org` and `runtime` when that
department should keep the generic templates. `--org`, `--runtime`,
`--preset`, `--lms`, and `--github-org` win when you pass them. The course
name and `--course-number` must share one prefix from the file.

## What it writes (default)

- `README.md`, `QUICKSTART.md`, `CONTRIBUTING.md`, `AGENTS.md`
- `docs/` stubs (projects, admin README/PLANNING, AI expectations)
- `assignments/`, `lectures/` (README, `module/` starter, empty `_quarto.yml`), `data/public/`
- `migration-docs/` (local legacy files; dumps stay gitignored)
- `.gitignore` (agent trees, restricted data, `migration-docs/`)

Not written unless you opt in: `Containerfile`, `pyproject.toml`, org
`release.yml`, GitHub Pages. Do not pass `symkit --scaffold` on a tree
this tool created.

When nested `symkit` runs: `AGENTS-SYMKIT.md`, pointer on `AGENTS.md`,
`.agents/` (gitignored), grok adapter by default, `docs/slos.md`.

## Path ownership

| Path | Owner |
|:--|:--|
| Course identity and layout | this repo (shape / runtime / org) |
| `docs/slos.md` | `symkit --docs slos` |
| `docs/ai-what-to-expect.md` | this repo (committed student handout; org overlay may replace) |
| `docs/ai/*` | symkit learner pack (copy-if-missing) |
| `.agents/`, adapters, `AGENTS-SYMKIT.md` | symkit |

Do not install `--role instructor` and then `--role learner` on the same
tree. Learner prune strips instructor agents.

## Tests

```bash
cargo +nightly fmt -- --check
cargo test
cargo clippy --all-targets -- -D warnings
./tests/smoke.sh
```

Command notes: [DEVELOPMENT.md](DEVELOPMENT.md).

## License

Apache License 2.0. See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).

Copyright (c) 2026, Nathaniel T. Berry.
