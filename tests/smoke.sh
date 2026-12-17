#!/usr/bin/env bash
# Copyright (c) 2026, Nathaniel T. Berry
# Licensed under the Apache License, Version 2.0.

# Integration gate for ./cli/symcourse new
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CLI="$ROOT/cli/symcourse"
fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }

[[ -x "$CLI" ]] || fail "cli/symcourse is not executable"

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

"$CLI" help >/dev/null
"$CLI" -h >/dev/null
"$CLI" list | grep -q 'shape    course' || fail "list defaults"
"$CLI" list | grep -q 'preset' || true
"$CLI" list | grep -q 'informatics' || fail "list informatics"
"$CLI" list | grep -q 'training' || fail "list training shape"
"$CLI" list | grep -q 'writing' || fail "list writing preset"
"$CLI" help | grep -q 'train' || fail "help train"
"$CLI" help | grep -q '  add ' || fail "help add"
"$CLI" help | grep -q '  setup ' || fail "help setup"
"$CLI" setup >"$TMP/setup.txt"
grep -q 'symcourse new <name> --course-number' "$TMP/setup.txt" || fail "setup course command"
grep -q -- '--preset informatics' "$TMP/setup.txt" || fail "setup lists the informatics preset"
if grep -q 'preset writing' "$TMP/setup.txt"; then
  fail "setup must not offer the training preset"
fi
grep -q 'symcourse train new <name>' "$TMP/setup.txt" || fail "setup pack command"
grep -q 'symcourse departments' "$TMP/setup.txt" || fail "setup department command"
if grep -q 'symcourse add' "$TMP/setup.txt"; then
  fail "setup outside a course must not offer assignment folders"
fi
"$CLI" list | grep -q 'Departments: symcourse departments' || fail "list departments"
"$CLI" help | grep -q 'create department' || fail "help create department"
"$CLI" help | grep -q 'edit department' || fail "help edit department"
"$CLI" help | grep -q 'delete department' || fail "help delete department"
"$CLI" departments | grep -q 'new:    symcourse create department' || fail "departments menu create"
"$CLI" departments | grep -q 'edit:   symcourse edit department' || fail "departments menu edit"
"$CLI" departments | grep -q 'delete: symcourse delete department' || fail "departments menu delete"
"$CLI" create --help | grep -q department || fail "create lists department"
"$CLI" edit --help | grep -q department || fail "edit lists department"
"$CLI" delete --help | grep -q department || fail "delete lists department"
if "$CLI" new --help | grep -q 'new department'; then
  fail "new must scaffold a course, not a department file"
fi

"$CLI" create department "$TMP/department.yml"
grep -q 'slug: msia' "$TMP/department.yml" || fail "create department template"
grep -q -- '- ian' "$TMP/department.yml" || fail "create department course numbers"
"$CLI" create department "$TMP/department.yml"
grep -q 'slug: msia' "$TMP/department.yml" || fail "create department must not replace"
EDIT="$TMP/mark-edit.sh"
printf '%s\n' '#!/bin/sh' 'printf "\n# edited\n" >> "$1"' >"$EDIT"
chmod +x "$EDIT"
VISUAL="$EDIT" "$CLI" edit department "$TMP/department.yml"
grep -q '# edited' "$TMP/department.yml" || fail "edit department did not run VISUAL"
"$CLI" create department "$TMP/to-delete.yml"
"$CLI" delete department "$TMP/to-delete.yml"
[[ ! -e "$TMP/to-delete.yml" ]] || fail "delete department left the file"
if "$CLI" new bio-101 "$TMP/bad-dept" \
  --course-number "BIO 101" \
  --course-title "Not IAN" \
  --department "$TMP/department.yml" \
  --no-agents >/dev/null 2>&1; then
  fail "department file must reject a course number outside its list"
fi

if "$CLI" new smoke-bad "$TMP/bad" >/dev/null 2>&1; then
  fail "new without --course-number/--course-title must fail"
fi
if "$CLI" new shape-train "$TMP/shape-train" \
  --course-number "TR 1" \
  --course-title "Nope" \
  --shape training \
  --no-agents >/dev/null 2>&1; then
  fail "new must reject the training shape"
fi
if "$CLI" new preset-writing "$TMP/preset-writing" \
  --course-number "TR 1" \
  --course-title "Nope" \
  --preset writing \
  --no-agents >/dev/null 2>&1; then
  fail "new must reject the writing preset"
fi
if "$CLI" new smoke-bad "$TMP/bad" --course-number X --course-title Y --shape nope >/dev/null 2>&1; then
  fail "unknown --shape must fail"
fi

# default: generic course, no runtime, no org
T1="$TMP/bio-101"
"$CLI" new bio-101 "$T1" \
  --course-number "BIO 101" \
  --course-title "Intro Biology" \
  --no-agents

[[ -f "$T1/README.md" ]] || fail "README"
[[ -f "$T1/assignments/README.md" ]] || fail "assignments"
[[ -f "$T1/lectures/_quarto.yml" ]] || fail "quarto yml"
[[ -f "$T1/lectures/module/index.md" ]] || fail "module index"
[[ -f "$T1/lectures/module/notes.md" ]] || fail "module notes"
[[ -f "$T1/lectures/module/session.md" ]] || fail "module session"
[[ -f "$T1/lectures/README.md" ]] || fail "lectures README"
grep -q 'lectures/module/' "$T1/lectures/README.md" || fail "lectures README names module starter"
grep -q 'index.md' "$T1/lectures/_quarto.yml" || fail "quarto names index.md"
grep -q 'the course LMS' "$T1/lectures/module/session.md" || fail "session card LMS"
[[ ! -e "$T1/lectures/session.md" ]] || fail "must not write lectures/session.md"
[[ ! -e "$T1/docs/modules" ]] || fail "must not write docs/modules"
[[ ! -d "$T1/lectures/module-00" ]] || fail "must not create module-00"
[[ ! -d "$T1/lectures/module-01" ]] || fail "must not create a numbered module"
if grep -q 'docs/modules' "$T1/README.md" "$T1/lectures/README.md" "$T1/QUICKSTART.md"; then
  fail "course docs must not mention docs/modules"
fi
[[ -f "$T1/docs/admin/PLANNING.md" ]] || fail "admin PLANNING"
[[ -d "$T1/.git" ]] || fail "git init"
git -C "$T1" branch --show-current | grep -qx worx || fail "default branch worx"
if grep -q develop "$T1/CONTRIBUTING.md" "$T1/README.md" "$T1/AGENTS.md" "$T1/QUICKSTART.md"; then
  fail "generic course docs must not name develop"
fi
grep -q 'worx' "$T1/CONTRIBUTING.md" || fail "generic CONTRIBUTING targets worx"
[[ ! -e "$T1/Containerfile" ]] || fail "default runtime none must not write Containerfile"
[[ ! -e "$T1/pyproject.toml" ]] || fail "default must not write pyproject.toml"
[[ ! -e "$T1/docs/admin/SLO.md" ]] || fail "must not write docs/admin/SLO.md"
[[ ! -e "$T1/docs/slos.md" ]] || fail "--no-agents must not write docs/slos.md"
grep -q "BIO 101" "$T1/README.md" || fail "course-number substitution"
grep -q "Intro Biology" "$T1/README.md" || fail "course-title substitution"
grep -q "the course LMS" "$T1/assignments/README.md" || fail "generic LMS wording"
[[ ! -e "$T1/assignments/labs/lab.md" ]] || fail "new must not write a lab stub"
[[ ! -e "$T1/assignments/checkpoints/checkpoint.md" ]] || fail "new must not write a checkpoint stub"
[[ ! -e "$T1/assignments/project/brief.md" ]] || fail "new must not write a project brief"
projects_readme="$(cat "$T1/docs/projects/README.md")"
if "$CLI" add --assignments quizzes "$T1" >/dev/null 2>&1; then
  fail "unknown assignment kind must fail"
fi
if "$CLI" add --assignments labs "$TMP" >/dev/null 2>&1; then
  fail "add must refuse a directory without assignments/README.md"
fi
"$CLI" add --assignments labs,checkpoints,projects --lms Canvas "$T1"
[[ -f "$T1/assignments/labs/lab.md" ]] || fail "lab stub"
[[ -f "$T1/assignments/checkpoints/checkpoint.md" ]] || fail "checkpoint stub"
[[ -f "$T1/assignments/project/brief.md" ]] || fail "project brief"
grep -q 'Canvas' "$T1/assignments/labs/lab.md" || fail "lab LMS"
grep -q 'lectures/module-NN/session.md' "$T1/assignments/checkpoints/checkpoint.md" || fail "checkpoint link"
grep -q 'docs/projects/' "$T1/assignments/project/brief.md" || fail "project brief points at docs/projects"
[[ "$projects_readme" == "$(cat "$T1/docs/projects/README.md")" ]] || fail "add must not rewrite docs/projects"
printf 'keep-lab\n' >"$T1/assignments/labs/lab.md"
"$CLI" add --assignments labs "$T1"
grep -q 'keep-lab' "$T1/assignments/labs/lab.md" || fail "add must not clobber a lab stub"
if grep -q "uncg-msia" "$T1/README.md"; then fail "generic README must not mention uncg-msia"; fi
if grep -q "Canvas" "$T1/README.md"; then fail "generic README must not mention Canvas"; fi
[[ -f "$T1/migration-docs/README.md" ]] || fail "default migration README"
[[ -f "$T1/migration-docs/.gitkeep" ]] || fail "default migration gitkeep"
grep -q 'Back it up somewhere else' "$T1/migration-docs/README.md" || fail "migration README copy"
grep -q 'BEGIN symcourse migration-docs' "$T1/.gitignore" || fail "gitignore migration block"
grep -q 'migration-docs/\*\*' "$T1/.gitignore" || fail "gitignore ignores migration dumps"

echo keep-me >>"$T1/README.md"
printf 'syllabus.pdf\n' >>"$T1/migration-docs/.gitkeep"
"$CLI" new bio-101 "$T1" \
  --course-number "BIO 101" \
  --course-title "Intro Biology" \
  --no-agents
grep -q keep-me "$T1/README.md" || fail "must not clobber README"
grep -q '!migration-docs/syllabus.pdf' "$T1/.gitignore" || fail "gitkeep path not un-ignored"

# --no-migration-docs skips the directory and does not refresh exceptions
T_OFF="$TMP/off-101"
"$CLI" new off-101 "$T_OFF" \
  --course-number "OFF 101" \
  --course-title "No Migration" \
  --no-migration-docs \
  --no-agents
[[ ! -e "$T_OFF/migration-docs" ]] || fail "--no-migration-docs must not write migration-docs"
grep -q 'BEGIN symcourse migration-docs' "$T_OFF/.gitignore" || fail "gitignore migration block without the directory"
grep -q 'migration-docs/\*\*' "$T_OFF/.gitignore" || fail "gitignore ignores migration dumps"
printf 'extra.pdf\n' >>"$T1/migration-docs/.gitkeep"
"$CLI" new bio-101 "$T1" \
  --course-number "BIO 101" \
  --course-title "Intro Biology" \
  --no-migration-docs \
  --no-agents
if grep -q '!migration-docs/extra.pdf' "$T1/.gitignore"; then
  fail "--no-migration-docs must not refresh gitkeep exceptions"
fi
[[ -f "$T1/migration-docs/README.md" ]] || fail "--no-migration-docs must not delete migration-docs"

# --lms and --github-org on generic shape
T1b="$TMP/bio-lms"
"$CLI" new bio-lms "$T1b" \
  --course-number "BIO 102" \
  --course-title "LMS Override" \
  --lms Moodle \
  --github-org example-edu \
  --no-agents
grep -q "Moodle" "$T1b/assignments/README.md" || fail "--lms Moodle"
grep -q "github.com/example-edu/bio-lms" "$T1b/README.md" || fail "--github-org clone URL"

# uv runtime, still generic org
T_UV="$TMP/stats-uv"
"$CLI" new stats-uv "$T_UV" \
  --course-number "STAT 200" \
  --course-title "Stats" \
  --runtime uv \
  --no-agents
[[ -f "$T_UV/Containerfile" ]] || fail "uv Containerfile"
[[ -f "$T_UV/pyproject.toml" ]] || fail "uv pyproject"
grep -q "SYMKIT_VERSION=0.2.0" "$T_UV/Containerfile" || fail "symkit pin"
grep -q "BEGIN symcourse runtime uv" "$T_UV/.gitignore" || fail "uv gitignore fragment"
if grep -q "uncg-msia" "$T_UV/QUICKSTART.md"; then fail "uv QUICKSTART must not hardcode uncg-msia"; fi
grep -q "the course LMS" "$T_UV/QUICKSTART.md" || fail "uv QUICKSTART uses default LMS"
if grep -q develop "$T_UV/QUICKSTART.md"; then fail "uv QUICKSTART must not name develop"; fi
grep -q 'not on worx' "$T_UV/scripts/install-learner-agents.sh" || fail "learner install names worx"

# pages extra, generic
T2="$TMP/hub-pages"
"$CLI" new hub-pages "$T2" \
  --course-number "HUB 1" \
  --course-title "Pages Course" \
  --with-pages \
  --github-org example-edu \
  --no-agents
[[ -f "$T2/site/index.html" ]] || fail "pages index"
[[ -f "$T2/.github/workflows/pages.yml" ]] || fail "pages workflow"
grep -q "example-edu.github.io/hub-pages" "$T2/site/README.md" || fail "pages URL from github-org"
if grep -q "uncg-msia" "$T2/site/index.html"; then fail "generic pages must not mention uncg-msia"; fi

# Informatics preset (stock remotes are uncg-msia / Canvas)
T3="$TMP/ian-6xx"
"$CLI" new ian-6xx "$T3" \
  --preset informatics \
  --course-number "IAN 6xx" \
  --course-title "Informatics course" \
  --no-agents
[[ -f "$T3/Containerfile" ]] || fail "preset informatics Containerfile"
[[ -f "$T3/.github/workflows/release.yml" ]] || fail "informatics release workflow"
grep -q "uncg-msia/.github/.github/workflows/create-release.yml" "$T3/.github/workflows/release.yml" || fail "informatics release uses github org"
grep -q "uncg-msia" "$T3/README.md" || fail "informatics README org"
grep -q "Canvas" "$T3/QUICKSTART.md" || fail "informatics QUICKSTART Canvas"
grep -q "Canvas" "$T3/lectures/module/session.md" || fail "informatics session card LMS"
[[ ! -e "$T3/docs/modules" ]] || fail "informatics must not write docs/modules"
grep -q "msia-faculty" "$T3/CONTRIBUTING.md" || fail "informatics faculty docs"
if grep -q develop "$T3/CONTRIBUTING.md" "$T3/README.md" "$T3/AGENTS.md" "$T3/QUICKSTART.md"; then
  fail "informatics course docs must not name develop"
fi
grep -q 'worx' "$T3/CONTRIBUTING.md" || fail "informatics CONTRIBUTING targets worx"

# department file: MSIA pack plus the ian course-number check
T_DEPT="$TMP/ian-dept"
"$CLI" new ian-dept "$T_DEPT" \
  --course-number "IAN 424" \
  --course-title "Department Course" \
  --department "$TMP/department.yml" \
  --no-agents
[[ -f "$T_DEPT/Containerfile" ]] || fail "department runtime uv"
[[ -f "$T_DEPT/.github/workflows/release.yml" ]] || fail "department informatics release workflow"
grep -q "uncg-msia/ian-dept" "$T_DEPT/README.md" || fail "department README org"
grep -q "Canvas" "$T_DEPT/QUICKSTART.md" || fail "department QUICKSTART Canvas"
grep -q 'branches: \[worx, main\]' "$T2/.github/workflows/pages.yml" || fail "pages workflow branches"

if command -v symkit >/dev/null 2>&1; then
  T4="$TMP/with-agents"
  "$CLI" new with-agents "$T4" \
    --course-number "CS 1" \
    --course-title "Agents Course"
  [[ -f "$T4/docs/slos.md" ]] || fail "nested --docs slos"
  [[ ! -e "$T4/docs/admin/SLO.md" ]] || fail "still no admin SLO"
  [[ -f "$T4/AGENTS-SYMKIT.md" ]] || fail "AGENTS-SYMKIT.md from nested install"
  grep -q AGENTS-SYMKIT.md "$T4/AGENTS.md" || fail "pointer on AGENTS.md"
  [[ ! -e "$T4/Containerfile" ]] || fail "nested install must not add Containerfile"
else
  printf 'note: symkit not on PATH; skipped nested-install checks\n'
fi

# training pack: rubric task, no course spine, learner export omits solutions/
if "$CLI" train new no-title "$TMP/no-title" >/dev/null 2>&1; then
  fail "train new without --title must fail"
fi
if "$CLI" train new informatics-pack "$TMP/informatics-pack" --title "Nope" --preset informatics >/dev/null 2>&1; then
  fail "train new must reject the informatics preset"
fi
if "$CLI" train new uv-pack "$TMP/uv-pack" --title "Nope" --runtime uv >/dev/null 2>&1; then
  fail "train new must reject runtime uv"
fi
if "$CLI" train new --help | grep -q 'course-number'; then
  fail "train new must not take a course number"
fi

T_TR="$TMP/abstract-workshop"
"$CLI" train new abstract-workshop "$T_TR" \
  --title "Abstract workshop" \
  --preset writing \
  --github-org example-edu
[[ -f "$T_TR/README.md" ]] || fail "train README"
[[ -f "$T_TR/training.yaml" ]] || fail "training.yaml"
[[ -f "$T_TR/trainings/README.md" ]] || fail "trainings readme"
[[ -d "$T_TR/.git" ]] || fail "train git init"
[[ -n "$(git -C "$T_TR" branch --show-current)" ]] || fail "train git init"
grep -q "Abstract workshop" "$T_TR/README.md" || fail "pack title"
grep -q "github.com/example-edu/abstract-workshop" "$T_TR/README.md" || fail "train github-org"
[[ ! -e "$T_TR/assignments" ]] || fail "train new must not write assignments"
[[ ! -e "$T_TR/migration-docs" ]] || fail "train new must not write migration-docs"
[[ ! -e "$T_TR/Containerfile" ]] || fail "train new runtime none"
[[ ! -e "$T_TR/pyproject.toml" ]] || fail "train new must not write pyproject.toml"
if grep -q 'migration-docs' "$T_TR/.gitignore"; then
  fail "train gitignore must not mention migration-docs"
fi

"$CLI" train add revise-abstract "$T_TR" --title "Revise the abstract"
[[ -f "$T_TR/trainings/revise-abstract/brief.md" ]] || fail "brief"
[[ -f "$T_TR/trainings/revise-abstract/workspace/response.md" ]] || fail "workspace"
[[ -f "$T_TR/trainings/revise-abstract/check.yaml" ]] || fail "check.yaml"
[[ -f "$T_TR/trainings/revise-abstract/check/rubric.md" ]] || fail "rubric"
[[ ! -e "$T_TR/trainings/revise-abstract/author" ]] || fail "train add must not write author"
grep -q 'Revise the abstract' "$T_TR/trainings/revise-abstract/brief.md" || fail "task title"
grep -q 'slug: revise-abstract' "$T_TR/training.yaml" || fail "task recorded"
"$CLI" train check revise-abstract --dir "$T_TR" | grep -q 'needs a person' || fail "rubric check"
[[ ! -e "$T_TR/trainings/revise-abstract/solutions" ]] || fail "solutions are opt-in"

"$CLI" train add with-answer "$T_TR" --title "With an answer" --solutions
[[ -f "$T_TR/trainings/with-answer/solutions/response.md" ]] || fail "solutions file"
grep -q 'With an answer' "$T_TR/trainings/with-answer/solutions/response.md" || fail "solutions title"
"$CLI" train check --solutions --dir "$T_TR" | grep -q 'with-answer: solution needs a person' || fail "solution rubric"
"$CLI" train check --solutions --dir "$T_TR" | grep -q 'revise-abstract: no solutions' || fail "missing solutions"

EXP="$TMP/abstract-workshop-learner"
"$CLI" train export "$EXP" --learner --pack "$T_TR"
[[ -f "$EXP/trainings/revise-abstract/brief.md" ]] || fail "export brief"
[[ -f "$EXP/trainings/revise-abstract/check/rubric.md" ]] || fail "export rubric"
[[ ! -e "$EXP/trainings/revise-abstract/author" ]] || fail "export must omit author"
[[ ! -e "$EXP/trainings/with-answer/solutions" ]] || fail "export must omit solutions"
[[ ! -e "$EXP/.git" ]] || fail "export must omit .git"
EXP_ANS="$TMP/abstract-workshop-answers"
"$CLI" train export "$EXP_ANS" --learner --with-solutions --pack "$T_TR"
[[ -f "$EXP_ANS/trainings/with-answer/solutions/response.md" ]] || fail "export keeps solutions"
[[ ! -e "$EXP_ANS/trainings/with-answer/author" ]] || fail "export with solutions still omits author"
if grep -q 'Facilitator notes' "$EXP/trainings/revise-abstract/brief.md"; then
  fail "export brief must not contain author notes"
fi

"$CLI" train add-module "$T_TR" --title "Greet by name" --file greet.py
[[ -f "$T_TR/trainings/module-01/workspace/instructions.md" ]] || fail "module instructions"
[[ ! -e "$T_TR/trainings/module-01/author" ]] || fail "module must not write author"
[[ -f "$T_TR/trainings/module-01/workspace/.gitkeep" ]] || fail "module gitkeep"
[[ ! -e "$T_TR/trainings/module-01/workspace/greet.py" ]] || fail "module must not write the work file"
grep -q 'slug: module-01' "$T_TR/training.yaml" || fail "module recorded"
grep -q 'Greet by name' "$T_TR/README.md" || fail "module readme row"
grep -q '!trainings/module-01/workspace/instructions.md' "$T_TR/.gitignore" || fail "module gitignore"
if "$CLI" train check module-01 --dir "$T_TR" >"$TMP/module-out" 2>"$TMP/module-err"; then
  fail "missing work file must fail the check"
fi
grep -q 'module-01: create workspace/greet.py' "$TMP/module-out" || fail "create line"
printf 'def greet(name):\n    return name\n' > "$T_TR/trainings/module-01/workspace/greet.py"
git -C "$T_TR" check-ignore -q "trainings/module-01/workspace/greet.py" || fail "work file must be ignored"
if git -C "$T_TR" check-ignore -q "trainings/module-01/workspace/instructions.md"; then
  fail "instructions must stay tracked"
fi
"$CLI" train add-module "$T_TR" --title "With a sample" --file answer.md --solutions
[[ -f "$T_TR/trainings/module-02/solutions/answer.md" ]] || fail "module solutions file"
grep -q '!trainings/module-02/workspace/instructions.md' "$T_TR/.gitignore" || fail "second module gitignore"

# a task can sit beside course files
"$CLI" train add critique "$T1" --title "Critique the brief"
[[ -f "$T1/trainings/critique/brief.md" ]] || fail "task inside a course"
[[ -f "$T1/assignments/README.md" ]] || fail "course files stay"
[[ -f "$T1/training.yaml" ]] || fail "course training.yaml"
grep -q 'keep-me' "$T1/README.md" || fail "train add must not rewrite the course README"

printf 'OK\n'
