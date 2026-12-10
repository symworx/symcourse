// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Training packs: a brief, a workspace, and a check. `symcourse new` stays a course.

use std::{
    collections::BTreeMap,
    fs,
    path::{
        Path,
        PathBuf,
    },
    process::Command,
};

use serde::{
    Deserialize,
    Serialize,
};

use crate::{
    assets::is_root,
    catalog::{
        Catalog,
        Resolve,
    },
    error::{
        Error,
        Result,
    },
    scaffold::{
        init_git,
        install_file,
        log,
        materialize,
    },
};

const TASK_FILES: &[(&str, &str)] = &[
    ("shapes/training/task/brief.md.tpl", "brief.md"),
    (
        "shapes/training/task/workspace/response.md.tpl",
        "workspace/response.md",
    ),
    ("shapes/training/task/check.yaml.tpl", "check.yaml"),
    ("shapes/training/task/check/rubric.md.tpl", "check/rubric.md"),
    ("shapes/training/task/author/notes.md.tpl", "author/notes.md"),
];

pub struct NewPack {
    pub name: String,
    pub outdir: PathBuf,
    pub title: String,
    pub runtime: Option<String>,
    pub preset: Option<String>,
    pub github_org: Option<String>,
}

pub struct AddTask {
    pub slug: String,
    pub dir: PathBuf,
    pub title: Option<String>,
    pub check: String,
    pub runtime: Option<String>,
    pub solutions: bool,
}

#[derive(Debug)]
pub struct CheckReport {
    pub lines: Vec<String>,
    pub failures: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TrainingFile {
    name: String,
    title: String,
    runtime: String,
    #[serde(default)]
    tasks: Vec<TrainingTask>,
}

#[derive(Debug, Deserialize, Serialize)]
struct TrainingTask {
    slug: String,
    title: String,
    check: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    runtime: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CheckFile {
    kind: String,
    #[serde(default)]
    file: String,
    #[serde(default)]
    run: String,
    #[serde(default)]
    cwd: String,
}

enum TaskOutcome {
    Line(String),
    Failed(String),
}

pub fn new_pack(root: &Path, req: &NewPack) -> Result<()> {
    if !valid_ident(&req.name) {
        return Err(Error::InvalidName(req.name.clone()));
    }
    let title = req.title.trim();
    if title.is_empty() {
        return Err(Error::MissingPackTitle);
    }
    if req.outdir.exists() && is_root(&req.outdir) {
        let shown = fs::canonicalize(&req.outdir).unwrap_or_else(|_| req.outdir.clone());
        return Err(Error::KitRoot(shown));
    }
    let template_dir = root.join("templates");
    if !template_dir.is_dir() {
        return Err(Error::TemplatesMissing(template_dir));
    }
    let catalog = Catalog::load(&root.join("catalog.yaml"))?;
    let (shape, runtime) = catalog.apply_train(req.preset.as_deref(), req.runtime.as_deref())?;
    let resolved = catalog.resolve(Resolve {
        shape: &shape,
        runtime: &runtime,
        org: "none",
        pages: false,
        lms: None,
        github_org: req.github_org.as_deref(),
        course_name: &req.name,
    })?;

    let mut vars = BTreeMap::new();
    vars.insert("PACK_NAME".to_string(), req.name.clone());
    vars.insert("PACK_TITLE".to_string(), title.to_string());
    vars.insert("RUNTIME".to_string(), runtime.clone());
    for (key, value) in &resolved.vars {
        vars.insert(key.clone(), value.clone());
    }

    log(&format!("Scaffolding pack {title}"));
    log(&format!("Destination: {}", req.outdir.display()));
    log(&format!("Catalog: shape={shape} runtime={runtime} org=none"));

    let (mut created, mut skipped) = materialize(&template_dir, &req.outdir, &resolved, &vars)?;
    let yaml_path = req.outdir.join("training.yaml");
    if yaml_path.exists() {
        log("skip (exists): training.yaml");
        skipped += 1;
    } else {
        save_training(
            &yaml_path,
            &TrainingFile {
                name: req.name.clone(),
                title: title.to_string(),
                runtime,
                tasks: Vec::new(),
            },
        )?;
        log("created: training.yaml");
        created += 1;
    }
    init_git(&req.outdir)?;
    log(&format!("Done. created={created} skipped={skipped}"));
    log("Next: symcourse train add <slug> --title \"Task title\"");
    Ok(())
}

pub fn add_task(root: &Path, req: &AddTask) -> Result<()> {
    if !valid_ident(&req.slug) {
        return Err(Error::InvalidName(req.slug.clone()));
    }
    if req.check != "rubric" {
        return Err(Error::UnknownId {
            kind: "check",
            ident: req.check.clone(),
            known: "rubric".to_string(),
        });
    }
    if is_root(&req.dir) {
        let shown = fs::canonicalize(&req.dir).unwrap_or_else(|_| req.dir.clone());
        return Err(Error::KitRoot(shown));
    }
    if !req.dir.is_dir() {
        return Err(Error::Msg(format!("pack directory not found: {}", req.dir.display())));
    }
    let catalog = Catalog::load(&root.join("catalog.yaml"))?;
    let task_runtime = req.runtime.as_deref().filter(|value| !value.is_empty());
    if let Some(runtime) = task_runtime {
        catalog.ensure_runtime("training", runtime)?;
    }

    let title = req
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(req.slug.as_str());
    let mut vars = BTreeMap::new();
    vars.insert("TASK_SLUG".to_string(), req.slug.clone());
    vars.insert("TASK_TITLE".to_string(), title.to_string());

    let template_dir = root.join("templates");
    let mut created = 0u32;
    let mut skipped = 0u32;
    for (src, rel) in TASK_FILES {
        let dest = format!("trainings/{}/{rel}", req.slug);
        install_file(&template_dir, &req.dir, src, &dest, &vars, &mut created, &mut skipped)?;
    }
    if req.solutions {
        let dest = format!("trainings/{}/solutions/response.md", req.slug);
        install_file(
            &template_dir,
            &req.dir,
            "shapes/training/task/solutions/response.md.tpl",
            &dest,
            &vars,
            &mut created,
            &mut skipped,
        )?;
    }

    let path = req.dir.join("training.yaml");
    let mut file = if path.is_file() {
        load_training(&path)?
    } else {
        let name = dir_name(&req.dir)?;
        TrainingFile {
            name: name.clone(),
            title: name,
            runtime: task_runtime.unwrap_or("none").to_string(),
            tasks: Vec::new(),
        }
    };
    if file.tasks.iter().any(|task| task.slug == req.slug) {
        log(&format!("skip (exists): training.yaml task {}", req.slug));
        skipped += 1;
    } else {
        file.tasks.push(TrainingTask {
            slug: req.slug.clone(),
            title: title.to_string(),
            check: "rubric".to_string(),
            runtime: task_runtime.map(ToString::to_string),
        });
        save_training(&path, &file)?;
        log(&format!("updated: training.yaml ({})", req.slug));
        created += 1;
    }
    log(&format!("Done. created={created} skipped={skipped}"));
    Ok(())
}

pub fn check(dir: &Path, slug: Option<&str>, solutions: bool) -> Result<CheckReport> {
    if is_root(dir) {
        return Err(Error::Msg(
            "this directory is the symcourse checkout; pass a training pack".into(),
        ));
    }
    let path = dir.join("training.yaml");
    if !path.is_file() {
        return Err(Error::Msg(format!("training.yaml not found: {}", path.display())));
    }
    let file = load_training(&path)?;
    let tasks: Vec<&TrainingTask> = if let Some(slug) = slug.filter(|value| !value.is_empty()) {
        let task = file
            .tasks
            .iter()
            .find(|task| task.slug == slug)
            .ok_or_else(|| Error::UnknownId {
                kind: "task",
                ident: slug.to_string(),
                known: known_tasks(&file),
            })?;
        vec![task]
    } else {
        file.tasks.iter().collect()
    };

    let mut lines = Vec::new();
    let mut failures = Vec::new();
    if tasks.is_empty() {
        lines.push("no tasks".to_string());
        return Ok(CheckReport { lines, failures });
    }
    for task in tasks {
        let outcome = if solutions {
            run_solutions(dir, task)?
        } else {
            run_task(dir, task)?
        };
        match outcome {
            TaskOutcome::Line(line) => lines.push(line),
            TaskOutcome::Failed(line) => failures.push(line),
        }
    }
    Ok(CheckReport { lines, failures })
}

pub fn export_learner(pack: &Path, dest: &Path, with_solutions: bool) -> Result<()> {
    if is_root(pack) {
        return Err(Error::Msg(
            "refusing to export the symcourse checkout; pass a training pack".into(),
        ));
    }
    if !pack.is_dir() {
        return Err(Error::Msg(format!("pack directory not found: {}", pack.display())));
    }
    if dest.exists() {
        return Err(Error::Msg(format!("export destination exists: {}", dest.display())));
    }
    if destination_inside(pack, dest)? {
        return Err(Error::Msg("export destination must be outside the pack".into()));
    }
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    copy_learner(pack, dest, with_solutions)?;
    log(&format!("exported: {}", dest.display()));
    log("omitted: author/");
    if with_solutions {
        log("kept: solutions/");
    } else {
        log("omitted: solutions/");
    }
    Ok(())
}

fn run_solutions(dir: &Path, task: &TrainingTask) -> Result<TaskOutcome> {
    let task_dir = dir.join("trainings").join(&task.slug);
    let solutions = task_dir.join("solutions");
    if !solutions.is_dir() {
        return Ok(TaskOutcome::Line(format!("{}: no solutions", task.slug)));
    }
    let spec = load_check(&task_dir, &task.slug)?;
    match spec.kind.as_str() {
        "rubric" => {
            require_rubric(&task_dir, &task.slug, &spec)?;
            Ok(TaskOutcome::Line(format!(
                "{}: solution needs a person (solutions/)",
                task.slug
            )))
        }
        "command" => run_overlaid_command(&task_dir, &solutions, &task.slug, &spec),
        other => Err(Error::UnknownId {
            kind: "check",
            ident: other.to_string(),
            known: "rubric, command".to_string(),
        }),
    }
}

fn run_overlaid_command(task_dir: &Path, solutions: &Path, slug: &str, spec: &CheckFile) -> Result<TaskOutcome> {
    if spec.run.trim().is_empty() {
        return Err(Error::Msg(format!("{slug}: command check has an empty run")));
    }
    let cwd_rel = if spec.cwd.is_empty() {
        "workspace"
    } else {
        spec.cwd.as_str()
    };
    let cwd = under_task(task_dir, cwd_rel)?;
    if !cwd.is_dir() {
        return Err(Error::Msg(format!("{slug}: check cwd not found: {cwd_rel}")));
    }
    let scratch = Scratch::new(slug)?;
    let staged = scratch.path.join("cwd");
    copy_tree(&cwd, &staged)?;
    copy_tree(solutions, &staged)?;
    let status = Command::new("sh")
        .arg("-c")
        .arg(&spec.run)
        .current_dir(&staged)
        .status()?;
    if status.success() {
        Ok(TaskOutcome::Line(format!("{slug}: solutions ok")))
    } else {
        Ok(TaskOutcome::Failed(format!(
            "{slug}: solutions check failed ({status})"
        )))
    }
}

fn run_task(dir: &Path, task: &TrainingTask) -> Result<TaskOutcome> {
    let task_dir = dir.join("trainings").join(&task.slug);
    let spec = load_check(&task_dir, &task.slug)?;
    match spec.kind.as_str() {
        "rubric" => {
            require_rubric(&task_dir, &task.slug, &spec)?;
            Ok(TaskOutcome::Line(format!(
                "{}: needs a person ({})",
                task.slug, spec.file
            )))
        }
        "command" => {
            if spec.run.trim().is_empty() {
                return Err(Error::Msg(format!("{}: command check has an empty run", task.slug)));
            }
            let cwd_rel = if spec.cwd.is_empty() {
                "workspace"
            } else {
                spec.cwd.as_str()
            };
            let cwd = under_task(&task_dir, cwd_rel)?;
            if !cwd.is_dir() {
                return Err(Error::Msg(format!("{}: check cwd not found: {cwd_rel}", task.slug)));
            }
            let status = Command::new("sh").arg("-c").arg(&spec.run).current_dir(&cwd).status()?;
            if status.success() {
                Ok(TaskOutcome::Line(format!("{}: ok", task.slug)))
            } else {
                Ok(TaskOutcome::Failed(format!("{}: check failed ({status})", task.slug)))
            }
        }
        other => Err(Error::UnknownId {
            kind: "check",
            ident: other.to_string(),
            known: "rubric, command".to_string(),
        }),
    }
}

fn load_check(task_dir: &Path, slug: &str) -> Result<CheckFile> {
    let check_path = task_dir.join("check.yaml");
    if !check_path.is_file() {
        return Err(Error::Msg(format!("{slug}: check.yaml not found")));
    }
    Ok(serde_yaml::from_str(&fs::read_to_string(&check_path)?)?)
}

fn require_rubric(task_dir: &Path, slug: &str, spec: &CheckFile) -> Result<()> {
    if spec.file.is_empty() {
        return Err(Error::Msg(format!("{slug}: rubric check needs file")));
    }
    let rubric = under_task(task_dir, &spec.file)?;
    if !rubric.is_file() {
        return Err(Error::Msg(format!("{slug}: rubric file not found: {}", spec.file)));
    }
    Ok(())
}

struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(slug: &str) -> Result<Self> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!("symcourse-train-{slug}-{nanos}"));
        fs::create_dir_all(&path)?;
        Ok(Self { path })
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn copy_tree(src: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".git" {
            continue;
        }
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            return Err(Error::Msg(format!("refusing to copy symlink: {}", path.display())));
        }
        let target = dest.join(name);
        if meta.is_dir() {
            copy_tree(&path, &target)?;
        } else if meta.is_file() {
            fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

fn under_task(task_dir: &Path, rel: &str) -> Result<PathBuf> {
    if rel.is_empty() || Path::new(rel).is_absolute() || rel.split(['/', '\\']).any(|part| part == "..") {
        return Err(Error::Msg(format!("check path must stay inside the task: {rel}")));
    }
    Ok(task_dir.join(rel))
}

fn destination_inside(pack: &Path, dest: &Path) -> Result<bool> {
    let pack = fs::canonicalize(pack)?;
    let mut missing = Vec::new();
    let mut cursor = dest;
    let existing = loop {
        if cursor.exists() {
            break fs::canonicalize(cursor)?;
        }
        let Some(parent) = cursor.parent() else {
            return Ok(false);
        };
        if let Some(name) = cursor.file_name() {
            missing.push(name.to_os_string());
        }
        if parent == cursor {
            return Ok(false);
        }
        cursor = parent;
    };
    let mut full = existing;
    for part in missing.iter().rev() {
        full.push(part);
    }
    Ok(full.starts_with(&pack))
}

fn copy_learner(src: &Path, dest: &Path, with_solutions: bool) -> Result<()> {
    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let name = entry.file_name();
        let label = name.to_string_lossy();
        if label == "author" || label == ".git" || (label == "solutions" && !with_solutions) {
            continue;
        }
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            continue;
        }
        let target = dest.join(&name);
        if meta.is_dir() {
            copy_learner(&path, &target, with_solutions)?;
        } else if meta.is_file() {
            fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

fn save_training(path: &Path, file: &TrainingFile) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(path, serde_yaml::to_string(file)?)?;
    Ok(())
}

fn load_training(path: &Path) -> Result<TrainingFile> {
    Ok(serde_yaml::from_str(&fs::read_to_string(path)?)?)
}

fn known_tasks(file: &TrainingFile) -> String {
    if file.tasks.is_empty() {
        "(none)".to_string()
    } else {
        file.tasks
            .iter()
            .map(|task| task.slug.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn dir_name(dir: &Path) -> Result<String> {
    let name = dir.file_name().and_then(|value| value.to_str()).unwrap_or("");
    if valid_ident(name) {
        Ok(name.to_string())
    } else {
        Err(Error::InvalidName(dir.display().to_string()))
    }
}

fn valid_ident(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scaffold::{
        NewCourse,
        scaffold,
    };

    fn kit() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn pack_req(outdir: PathBuf, name: &str) -> NewPack {
        NewPack {
            name: name.to_string(),
            outdir,
            title: "Abstract workshop".to_string(),
            runtime: None,
            preset: Some("writing".to_string()),
            github_org: None,
        }
    }

    #[test]
    fn train_new_writes_a_rubric_pack_and_rejects_course_preset() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("abstract-workshop");
        let mut req = pack_req(out.clone(), "abstract-workshop");
        req.github_org = Some("example-edu".to_string());
        new_pack(&kit(), &req).unwrap();

        let readme = fs::read_to_string(out.join("README.md")).unwrap();
        assert!(readme.contains("Abstract workshop"), "{readme}");
        assert!(readme.contains("github.com/example-edu/abstract-workshop"), "{readme}");
        assert!(out.join("training.yaml").is_file());
        assert!(out.join("trainings/README.md").is_file());
        assert!(out.join(".git").is_dir());
        assert!(!out.join("assignments").exists());
        assert!(!out.join("migration-docs").exists());
        assert!(!out.join("Containerfile").exists());
        assert!(!out.join("pyproject.toml").exists());
        let gitignore = fs::read_to_string(out.join(".gitignore")).unwrap();
        assert!(!gitignore.contains("migration-docs"), "{gitignore}");

        let err = new_pack(
            &kit(),
            &NewPack {
                name: "msia-pack".to_string(),
                outdir: tmp.path().join("msia-pack"),
                title: "Nope".to_string(),
                runtime: None,
                preset: Some("msia".to_string()),
                github_org: None,
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("symcourse new"), "{err}");

        let err = new_pack(
            &kit(),
            &NewPack {
                name: "uv-pack".to_string(),
                outdir: tmp.path().join("uv-pack"),
                title: "Nope".to_string(),
                runtime: Some("uv".to_string()),
                preset: None,
                github_org: None,
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("runtime 'uv'"), "{err}");
    }

    #[test]
    fn add_check_and_export_a_rubric_task() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("abstract-workshop");
        new_pack(&kit(), &pack_req(out.clone(), "abstract-workshop")).unwrap();
        let add = AddTask {
            slug: "revise-abstract".to_string(),
            dir: out.clone(),
            title: Some("Revise the abstract".to_string()),
            check: "rubric".to_string(),
            runtime: None,
            solutions: false,
        };
        add_task(&kit(), &add).unwrap();
        let brief = fs::read_to_string(out.join("trainings/revise-abstract/brief.md")).unwrap();
        assert!(brief.contains("Revise the abstract"), "{brief}");
        assert!(out.join("trainings/revise-abstract/workspace/response.md").is_file());
        assert!(out.join("trainings/revise-abstract/check/rubric.md").is_file());
        assert!(out.join("trainings/revise-abstract/author/notes.md").is_file());
        let yaml = fs::read_to_string(out.join("training.yaml")).unwrap();
        assert_eq!(yaml.matches("slug:").count(), 1, "{yaml}");

        let notes = fs::read_to_string(out.join("trainings/revise-abstract/author/notes.md")).unwrap();
        add_task(&kit(), &add).unwrap();
        assert_eq!(
            fs::read_to_string(out.join("trainings/revise-abstract/author/notes.md")).unwrap(),
            notes
        );
        let yaml = fs::read_to_string(out.join("training.yaml")).unwrap();
        assert_eq!(yaml.matches("slug:").count(), 1, "{yaml}");

        assert!(!out.join("trainings/revise-abstract/solutions").exists());
        let report = check(&out, Some("revise-abstract"), false).unwrap();
        assert!(report.failures.is_empty(), "{:?}", report.failures);
        assert!(
            report.lines.iter().any(|line| line.contains("needs a person")),
            "{:?}",
            report.lines
        );

        let exported = tmp.path().join("learner");
        export_learner(&out, &exported, false).unwrap();
        assert!(exported.join("trainings/revise-abstract/brief.md").is_file());
        assert!(!exported.join("trainings/revise-abstract/author").exists());
        assert!(!exported.join(".git").exists());
        let tree = fs::read_to_string(exported.join("trainings/revise-abstract/brief.md")).unwrap();
        assert!(!tree.contains("Facilitator notes"), "{tree}");

        let err = add_task(
            &kit(),
            &AddTask {
                slug: "bad slug".to_string(),
                dir: out.clone(),
                title: None,
                check: "rubric".to_string(),
                runtime: None,
                solutions: false,
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("invalid name"), "{err}");

        let err = add_task(
            &kit(),
            &AddTask {
                slug: "typed".to_string(),
                dir: out,
                title: None,
                check: "command".to_string(),
                runtime: None,
                solutions: false,
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("unknown --check"), "{err}");
    }

    #[test]
    fn add_inside_a_course_keeps_course_files() {
        let tmp = tempfile::tempdir().unwrap();
        let course = tmp.path().join("bio-101");
        scaffold(
            &kit(),
            &NewCourse {
                course_name: "bio-101".to_string(),
                outdir: course.clone(),
                course_number: "BIO 101".to_string(),
                course_title: "Intro Biology".to_string(),
                shape: None,
                runtime: Some("none".to_string()),
                org: None,
                preset: None,
                lms: None,
                github_org: None,
                with_pages: false,
                with_agents: false,
                adapters: None,
                migration_docs: false,
                department: None,
            },
        )
        .unwrap();
        add_task(
            &kit(),
            &AddTask {
                slug: "critique".to_string(),
                dir: course.clone(),
                title: Some("Critique the brief".to_string()),
                check: "rubric".to_string(),
                runtime: None,
                solutions: false,
            },
        )
        .unwrap();
        assert!(course.join("assignments/README.md").is_file());
        assert!(course.join("trainings/critique/brief.md").is_file());
        let yaml = fs::read_to_string(course.join("training.yaml")).unwrap();
        assert!(yaml.contains("name: bio-101"), "{yaml}");
        assert!(yaml.contains("slug: critique"), "{yaml}");
    }

    #[test]
    fn command_check_reports_ok_and_failure() {
        let tmp = tempfile::tempdir().unwrap();
        let pack = tmp.path().join("drill");
        for slug in ["pass", "fail"] {
            fs::create_dir_all(pack.join(format!("trainings/{slug}/workspace"))).unwrap();
        }
        fs::write(
            pack.join("trainings/pass/check.yaml"),
            "kind: command\nrun: exit 0\ncwd: workspace\n",
        )
        .unwrap();
        fs::write(
            pack.join("trainings/fail/check.yaml"),
            "kind: command\nrun: exit 1\ncwd: workspace\n",
        )
        .unwrap();
        fs::write(
            pack.join("training.yaml"),
            "name: drill\ntitle: Drill\nruntime: none\ntasks:\n  - slug: pass\n    title: Pass\n    check: command\n  - slug: fail\n    title: Fail\n    check: command\n",
        )
        .unwrap();
        let report = check(&pack, None, false).unwrap();
        assert!(report.lines.iter().any(|line| line == "pass: ok"), "{:?}", report.lines);
        assert!(
            report.failures.iter().any(|line| line.contains("fail: check failed")),
            "{:?}",
            report.failures
        );
    }

    #[test]
    fn add_solutions_writes_the_sample_and_a_rerun_leaves_it() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("abstract-workshop");
        new_pack(&kit(), &pack_req(out.clone(), "abstract-workshop")).unwrap();
        add_task(
            &kit(),
            &AddTask {
                slug: "say-why".to_string(),
                dir: out.clone(),
                title: Some("Say why it compiles".to_string()),
                check: "rubric".to_string(),
                runtime: None,
                solutions: true,
            },
        )
        .unwrap();
        let sample = out.join("trainings/say-why/solutions/response.md");
        let text = fs::read_to_string(&sample).unwrap();
        assert!(text.contains("Say why it compiles"), "{text}");
        assert!(text.contains("Solution"), "{text}");
        add_task(
            &kit(),
            &AddTask {
                slug: "say-why".to_string(),
                dir: out.clone(),
                title: Some("Say why it compiles".to_string()),
                check: "rubric".to_string(),
                runtime: None,
                solutions: true,
            },
        )
        .unwrap();
        assert_eq!(fs::read_to_string(&sample).unwrap(), text);
    }

    #[test]
    fn solutions_overlay_runs_on_a_copy_and_export_can_keep_them() {
        let tmp = tempfile::tempdir().unwrap();
        let pack = tmp.path().join("drill");
        let task = pack.join("trainings/values-move");
        fs::create_dir_all(task.join("workspace")).unwrap();
        fs::write(task.join("workspace/marker"), "starter\n").unwrap();
        fs::create_dir_all(task.join("solutions")).unwrap();
        fs::write(task.join("solutions/marker"), "answer\n").unwrap();
        fs::write(
            task.join("check.yaml"),
            "kind: command\nrun: grep -q answer marker\ncwd: workspace\n",
        )
        .unwrap();

        let prose = pack.join("trainings/say-why");
        fs::create_dir_all(prose.join("check")).unwrap();
        fs::create_dir_all(prose.join("solutions")).unwrap();
        fs::write(prose.join("check/rubric.md"), "# Rubric\n").unwrap();
        fs::write(prose.join("check.yaml"), "kind: rubric\nfile: check/rubric.md\n").unwrap();

        fs::create_dir_all(pack.join("trainings/give-it-back/workspace")).unwrap();
        fs::write(
            pack.join("trainings/give-it-back/check.yaml"),
            "kind: command\nrun: exit 0\ncwd: workspace\n",
        )
        .unwrap();
        fs::write(
            pack.join("training.yaml"),
            "name: drill\ntitle: Drill\nruntime: none\ntasks:\n  - slug: values-move\n    title: Values move\n    check: command\n  - slug: say-why\n    title: Say why\n    check: rubric\n  - slug: give-it-back\n    title: Give it back\n    check: command\n",
        )
        .unwrap();

        let learner = check(&pack, None, false).unwrap();
        assert!(
            learner.failures.iter().any(|line| line.contains("values-move:")),
            "{:?}",
            learner.failures
        );
        assert_eq!(fs::read_to_string(task.join("workspace/marker")).unwrap(), "starter\n");

        let solved = check(&pack, None, true).unwrap();
        assert!(solved.failures.is_empty(), "{:?}", solved.failures);
        assert!(
            solved.lines.iter().any(|line| line == "values-move: solutions ok"),
            "{:?}",
            solved.lines
        );
        assert!(
            solved
                .lines
                .iter()
                .any(|line| line.contains("say-why: solution needs a person")),
            "{:?}",
            solved.lines
        );
        assert!(
            solved
                .lines
                .iter()
                .any(|line| line.contains("give-it-back: no solutions")),
            "{:?}",
            solved.lines
        );
        assert_eq!(fs::read_to_string(task.join("workspace/marker")).unwrap(), "starter\n");

        let hidden = tmp.path().join("hidden");
        export_learner(&pack, &hidden, false).unwrap();
        assert!(!hidden.join("trainings/values-move/solutions").exists());
        assert!(hidden.join("trainings/values-move/workspace/marker").is_file());

        let shown = tmp.path().join("shown");
        export_learner(&pack, &shown, true).unwrap();
        assert_eq!(
            fs::read_to_string(shown.join("trainings/values-move/solutions/marker")).unwrap(),
            "answer\n"
        );
    }
}
