# __COURSE_CODE__ — __COURSE_TITLE__

Informatics course materials.

Pull course materials from this repository; **upload all graded work on __LMS__**.

## Students: getting started

Follow the org-wide account / invitation steps on the
[organization page](https://github.com/__GITHUB_ORG__),
then **[QUICKSTART.md](QUICKSTART.md)** (clone `worx`, container or `uv`, smoke test).

Short version:

```bash
__CLONE_SNIPPET__
cd __COURSE_NAME__
git checkout worx && git fetch origin
```

Then open:

- [QUICKSTART.md](QUICKSTART.md) — environment
- [docs/](docs/) — handbook, projects, admin, and [docs/slos.md](docs/slos.md) as they are authored
- [lectures/](lectures/) — notes, and a session card when a module meets live
- [assignments/](assignments/) — graded prompts → submit on __LMS__
- [docs/ai-what-to-expect.md](docs/ai-what-to-expect.md) — AI expectations

## Repository map

| Path | Contents |
|:--|:--|
| `QUICKSTART.md` | Clone `worx`, environment, smoke test |
| `CONTRIBUTING.md` | Small materials fixes (PRs target `worx`) |
| `docs/` | Handbook, projects, admin notes |
| `docs/ai-what-to-expect.md` | Student AI expectations |
| `lectures/` | Notes, optional session cards, optional Quarto sources |
| `assignments/` | Labs and portfolio prompts → __LMS__ |
| `data/` | Public sample data only |
| `Containerfile` | Reproducible runtime |
| `.devcontainer/` | VS Code / Cursor dev container |

## Faculty

This is the **faculty master**, not a term repo. Author on `worx`. When students should see a drop, tag `vYYYY.S.m` on `worx`. How-tos: [faculty docs](__FACULTY_DOCS__).
