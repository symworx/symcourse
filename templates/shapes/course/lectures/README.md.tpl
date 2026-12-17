# Lectures

Teachable notes by **module** (not calendar day numbers).

**__COURSE_CODE__ — __COURSE_TITLE__**

**Grading criteria and weights: __LMS__ only.** This repo describes materials
and *what to do*; submit work on **__LMS__**.

Add `lectures/module-NN/` when the spine is locked. A live meeting gets a
session card. Copy [`session.md`](session.md) to
`lectures/module-NN/session.md`. A notes-only module skips that file.

| Artifact | Path | Role |
|:--|:--|:--|
| **Session card** | `lectures/module-NN/session.md` | Live meeting: timed sketch, prep, leave-with |
| **Lecture notes** | `lectures/module-NN/notes.md` | Content notes, including outcomes |
| **Slides source** | `lectures/module-NN/index.qmd` | Optional Quarto / Reveal source |

Do not put calendar due dates in these files.

**Slides (optional, Quarto Reveal):** render `index.qmd` only. Leave
`session.md` and `notes.md` off the render list. Output under
`lectures/_built/` is gitignored.

```bash
cd lectures && quarto render
```

Add module rows here as notes exist.
