# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased] 

### Added

## [0.3.1] - 2026-12-17

### Added

- Added `CITATION.cff` 

## [0.3.0] - 2026-12-17

### Added

- `symcourse setup` starts with a course or a training pack, then runs `new`, `train new`, or `add`. The department file is offered only on the course path. Without a terminal it prints those commands and exits. In a course directory it only asks which assignment folders to add.
- `symcourse add --assignments labs,checkpoints,projects` writes blank stubs under `assignments/labs/`, `assignments/checkpoints/`, and `assignments/project/`. Pass one or more names. `--lms` defaults to `the course LMS`. Existing files are skipped. `docs/projects/` is left as `symcourse new` wrote it. A directory without `assignments/README.md` is refused.
- `symcourse train` scaffolds a training pack. `train new` writes the pack (default runtime `none`). `train add` writes a rubric task under `trainings/<slug>/`. `--solutions` also writes `solutions/response.md`. `train add-module` writes the next `trainings/module-NN/` with tracked `instructions.md` and leaves the learner file untracked. `--file` names that file. `--solutions` writes an empty `solutions/<file>`. The workspace gitignore block is rebuilt from each `workspace/.gitkeep`. `train check` lists rubric tasks and runs command checks. A `work:` field prints `create workspace/<file>` when that file is missing and does not run the command. `train check --solutions` overlays `solutions/` onto a copy of the workspace. `train export --learner` copies the pack and omits `solutions/`. `--with-solutions` keeps `solutions/`. Shape `training` and preset `writing` are rejected by `symcourse new`.

### Changed

- The course org overlay is `informatics` (`--org informatics`, `--preset informatics`). Templates use `__LMS__`, `__GITHUB_ORG__`, and `__FACULTY_DOCS__`. Stock vars stay Canvas, `uncg-msia`, and `msia-faculty`. The stock department file stays MSIA (`slug: msia`, course-number prefix `ian`) and selects that overlay.
- Course scaffold no longer writes `docs/modules/`. `lectures/module/` is the copy-me starter (`index.md`, `notes.md`, `session.md`). Copy it to `lectures/module-NN/` when the spine is locked. `symcourse new` does not create numbered module folders. Outcomes stay in the notes. Quarto renders `index.md` only.
- A training task no longer includes `author/`. The module task text is `workspace/instructions.md`. `export --learner` still skips a leftover `author/` directory.
- `train new` runs `git init` on the local default branch. Training `AGENTS.md` and `CONTRIBUTING.md` do not name a branch.
- The training pack README ends with one copyright line and a link to the symcourse package. Module files do not.

### Fixed

- A closed stdout pipe exits 0. `symcourse help | head` no longer prints `error: Broken pipe`.

## [0.2.1] - 2026-11-07

### Added

- `symcourse new` writes `migration-docs/` for local legacy files. `--no-migration-docs` skips the directory and does not refresh `.gitkeep` exceptions. Dumps stay gitignored unless a path is listed in `migration-docs/.gitkeep`.
- `symcourse help` groups `departments`, `create department`, `edit department`, and `delete department` in one section. `symcourse departments` uses the arrow keys for `new`, `edit`, `delete`, and `quit`. Enter selects. `q` or Ctrl-C quits. Without a terminal it prints the shortcuts and exits. `create department` writes `~/.local/symcourse/department.yml` unless a path or `SYMCOURSE_DEPARTMENT` is set. `edit department` opens it in `$VISUAL` or `$EDITOR`, and `delete department` removes it. The stock file is MSIA (`org: msia`, `runtime: uv`) and accepts the course-number prefix `ian`. `new --department <file>` checks the course name and course number, and fills org, runtime, LMS, and GitHub org when those flags are omitted.

## [0.2.0] - 2026-10-01

### Added

- GitHub Actions CI on `worx`: fmt, clippy, tests, and `./tests/smoke.sh`.
- Release workflow that publishes to crates.io when a `v*` tag is pushed, after the tag matches `Cargo.toml` and `CHANGELOG.md` has `## [X.Y.Z]`.

### Changed

- Copyright holder is Nathaniel T. Berry. The license stays Apache-2.0.
- `v0.1.0` stays the published 0.1.0 crate and is not republished.

## [0.1.0] - 2026-09-21

### Added

- Rust binary `symcourse`. `./cli/symcourse` builds it; `cargo install --locked --path .` installs this checkout. The binary scaffolds a course repository from `catalog.yaml` and `templates/`.

## Version Links

[0.3.1]: https://github.com/symworx/symcourse/releases/tag/v0.3.1
[0.3.0]: https://github.com/symworx/symcourse/releases/tag/v0.3.0
[0.2.1]: https://github.com/symworx/symcourse/releases/tag/v0.2.1
[0.2.0]: https://github.com/symworx/symcourse/releases/tag/v0.2.0
[0.1.0]: https://github.com/symworx/symcourse/releases/tag/v0.1.0
