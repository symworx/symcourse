// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! `symcourse new`: course tree, optional uv lock, nested symkit install.

use std::{
    collections::BTreeMap,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
};

use super::{
    files::{
        self,
        init_git,
        log,
        materialize,
    },
    migration,
};
use crate::{
    catalog::{
        Catalog,
        Resolve,
    },
    departments,
    error::{
        Error,
        Result,
    },
};

pub struct NewCourse {
    pub course_name: String,
    pub outdir: PathBuf,
    pub course_number: String,
    pub course_title: String,
    pub shape: Option<String>,
    pub runtime: Option<String>,
    pub org: Option<String>,
    pub preset: Option<String>,
    pub lms: Option<String>,
    pub github_org: Option<String>,
    pub with_pages: bool,
    pub with_agents: bool,
    pub adapters: Option<String>,
    pub migration_docs: bool,
    pub department: Option<PathBuf>,
}

pub fn scaffold(root: &Path, req: &NewCourse) -> Result<()> {
    if !valid_course_name(&req.course_name) {
        return Err(Error::InvalidCourseName(req.course_name.clone()));
    }

    let catalog_path = root.join("catalog.yaml");
    let template_dir = root.join("templates");
    if !template_dir.is_dir() {
        return Err(Error::TemplatesMissing(template_dir));
    }
    let catalog = Catalog::load(&catalog_path)?;
    let (shape, mut runtime, mut org) = catalog.apply_preset(
        req.preset.as_deref(),
        req.shape.as_deref(),
        req.runtime.as_deref(),
        req.org.as_deref(),
    )?;
    catalog.ensure_shape_command(&shape, "new")?;
    if req.course_number.is_empty() {
        return Err(Error::MissingCourseNumber);
    }
    if req.course_title.is_empty() {
        return Err(Error::MissingCourseTitle);
    }
    let department = req.department.as_deref().map(departments::load).transpose()?;
    if let Some(dept) = &department {
        dept.check_course(&req.course_name, &req.course_number)?;
    }
    if let Some(dept) = &department {
        if !flag_set(&req.org) && req.preset.is_none() {
            if let Some(value) = &dept.org {
                org = value.clone();
            }
        }
        if !flag_set(&req.runtime) && req.preset.is_none() {
            if let Some(value) = &dept.runtime {
                runtime = value.clone();
            }
        }
    }
    catalog.ensure_runtime(&shape, &runtime)?;
    let resolved = catalog.resolve(Resolve {
        shape: &shape,
        runtime: &runtime,
        org: &org,
        pages: req.with_pages,
        lms: req.lms.as_deref(),
        github_org: req.github_org.as_deref(),
        course_name: &req.course_name,
    })?;

    let mut vars = BTreeMap::new();
    vars.insert("COURSE_NAME".to_string(), req.course_name.clone());
    vars.insert("COURSE_TITLE".to_string(), req.course_title.clone());
    vars.insert("COURSE_CODE".to_string(), req.course_number.clone());
    vars.insert("COURSE_PY".to_string(), req.course_name.replace('-', "_"));
    vars.insert("VENV_NAME".to_string(), format!("{}-venv", req.course_name));
    for (key, value) in &resolved.vars {
        vars.insert(key.clone(), value.clone());
    }
    if let Some(dept) = &department {
        departments::overlay(
            &mut vars,
            dept,
            &req.course_name,
            flag_set(&req.lms),
            flag_set(&req.github_org),
        );
    }

    log(&format!("Scaffolding {} — {}", req.course_number, req.course_title));
    log(&format!("Destination: {}", req.outdir.display()));
    log(&format!(
        "Catalog: shape={} runtime={} org={}",
        resolved.shape, resolved.runtime, resolved.org
    ));
    if req.with_pages {
        log("Pages hub: yes");
    } else {
        log("Pages hub: no (pass --with-pages to include)");
    }
    if req.with_agents {
        log("Agents: nested symkit install (pass --no-agents to skip)");
    } else {
        log("Agents: no");
    }
    if let (Some(dept), Some(path)) = (&department, req.department.as_deref()) {
        log(&format!(
            "Department: {} ({}) from {}",
            dept.slug,
            dept.course_numbers.join(", "),
            path.display()
        ));
    }

    let (mut created, mut skipped) = materialize(&template_dir, &req.outdir, &resolved, &vars)?;

    if req.migration_docs {
        migration::write_migration(&template_dir, &req.outdir, &mut created, &mut skipped)?;
    } else {
        log("migration-docs: skipped (--no-migration-docs)");
    }

    let pages_script = req.outdir.join("scripts/build-pages.sh");
    if pages_script.is_file() {
        files::make_exec(&pages_script)?;
    }

    if resolved.runtime == "uv" {
        maybe_uv_lock(&req.outdir, &mut created, &mut skipped)?;
    }

    init_git(&req.outdir)?;

    install_agents(req)?;

    log(&format!("Done. created={created} skipped={skipped}"));
    log("Next: edit README, add a handbook when the spine is stable.");
    log("Do not commit .agents/ / .grok/ / .claude/ / .codex/.");
    log("Published SLOs: docs/slos.md (from nested symkit --docs slos).");
    Ok(())
}

fn flag_set(value: &Option<String>) -> bool {
    value.as_deref().is_some_and(|text| !text.is_empty())
}

fn valid_course_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn maybe_uv_lock(outdir: &Path, created: &mut u32, skipped: &mut u32) -> Result<()> {
    let pyproject = outdir.join("pyproject.toml");
    let lock = outdir.join("uv.lock");
    if pyproject.is_file() && on_path("uv") {
        if lock.is_file() {
            log("skip (exists): uv.lock");
            *skipped += 1;
            return Ok(());
        }
        log("writing uv.lock");
        let status = Command::new("uv").arg("lock").current_dir(outdir).status()?;
        if !status.success() {
            return Err(Error::Msg(format!("uv lock failed ({status})")));
        }
        *created += 1;
        Ok(())
    } else if !lock.is_file() {
        files::warn(&format!(
            "uv not on PATH; skip uv.lock. Run: cd {} && uv lock",
            outdir.display()
        ));
        Ok(())
    } else {
        Ok(())
    }
}

fn install_agents(req: &NewCourse) -> Result<()> {
    if !req.with_agents {
        log("agents: skipped (--no-agents)");
        return Ok(());
    }
    let mut argv = vec![
        "symkit".to_string(),
        "install".to_string(),
        req.outdir.display().to_string(),
        "--harness".to_string(),
        "teaching".to_string(),
        "--role".to_string(),
        "instructor".to_string(),
        "--docs".to_string(),
        "slos".to_string(),
        "--yes".to_string(),
    ];
    if let Some(adapters) = req.adapters.as_deref().filter(|s| !s.is_empty()) {
        argv.push("--adapters".to_string());
        argv.push(adapters.to_string());
    }
    if !on_path("symkit") {
        files::warn("symkit not on PATH; skip agent install.");
        files::warn(&format!("Next: {}", argv.join(" ")));
        return Ok(());
    }
    log("Installing teaching harness (instructor + --docs slos; no --scaffold)");
    let mut cmd = Command::new("symkit");
    cmd.args(&argv[1..]);
    let status = cmd.status()?;
    if !status.success() {
        return Err(Error::Msg(format!("symkit install failed ({status})")));
    }
    Ok(())
}

fn on_path(bin: &str) -> bool {
    match Command::new(bin)
        .arg("--help")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
    {
        Ok(_) => true,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
    };

    use super::{
        super::create_department,
        NewCourse,
        scaffold,
    };

    fn kit() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn new_req(outdir: PathBuf, name: &str) -> NewCourse {
        NewCourse {
            course_name: name.to_string(),
            outdir,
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
            migration_docs: true,
            department: None,
        }
    }

    #[test]
    fn department_file_selects_msia_and_rejects_other_numbers() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("ian-6xx");
        let mut req = new_req(out.clone(), "ian-6xx");
        req.course_number = "IAN 6xx".to_string();
        req.course_title = "Course title".to_string();
        req.runtime = None;
        req.department = Some(kit().join("templates/department.yml"));
        req.migration_docs = false;
        scaffold(&kit(), &req).unwrap();
        let readme = fs::read_to_string(out.join("README.md")).unwrap();
        assert!(readme.contains("uncg-msia/ian-6xx"), "{readme}");
        assert!(out.join("Containerfile").is_file());
        assert!(out.join(".github/workflows/release.yml").is_file());

        let bad = tmp.path().join("bio-101");
        let mut rejected = new_req(bad, "bio-101");
        rejected.runtime = None;
        rejected.department = Some(kit().join("templates/department.yml"));
        let err = scaffold(&kit(), &rejected).unwrap_err();
        assert!(err.to_string().contains("ian"), "{err}");
    }

    #[test]
    fn department_without_org_overlays_generic_templates() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("department.yml");
        fs::write(
            &file,
            "version: 1\nslug: bio\nname: Biology\nlms: Moodle\ngithub_org: example-edu\ncourse_numbers:\n  - bio\n",
        )
        .unwrap();
        let out = tmp.path().join("bio-101");
        let mut req = new_req(out.clone(), "bio-101");
        req.runtime = None;
        req.department = Some(file);
        req.migration_docs = false;
        scaffold(&kit(), &req).unwrap();
        let readme = fs::read_to_string(out.join("README.md")).unwrap();
        assert!(readme.contains("Moodle"), "{readme}");
        assert!(readme.contains("github.com/example-edu/bio-101"), "{readme}");
        assert!(!out.join("Containerfile").exists());
        assert!(!out.join(".github/workflows/release.yml").exists());
    }

    #[test]
    fn explicit_runtime_overrides_department_and_create_does_not_replace() {
        let tmp = tempfile::tempdir().unwrap();
        let created = create_department(&kit(), tmp.path()).unwrap();
        assert_eq!(created, tmp.path().join("department.yml"));
        let first = fs::read_to_string(&created).unwrap();
        assert!(first.contains("slug: msia"), "{first}");
        fs::write(&created, first.replace("slug: msia", "slug: edited")).unwrap();
        create_department(&kit(), &created).unwrap();
        let second = fs::read_to_string(&created).unwrap();
        assert!(second.contains("slug: edited"), "{second}");
        let err = create_department(&kit(), &kit().join("department.yml")).unwrap_err();
        assert!(err.to_string().contains("symcourse checkout"), "{err}");

        let out = tmp.path().join("ian-6xx");
        let mut req = new_req(out.clone(), "ian-6xx");
        req.course_number = "IAN 6xx".to_string();
        req.course_title = "Course title".to_string();
        req.runtime = Some("none".to_string());
        req.department = Some(kit().join("templates/department.yml"));
        req.migration_docs = false;
        scaffold(&kit(), &req).unwrap();
        assert!(!out.join("Containerfile").exists());
        assert!(out.join(".github/workflows/release.yml").is_file());
    }

    #[test]
    fn new_rejects_the_training_shape_and_writing_preset() {
        let tmp = tempfile::tempdir().unwrap();
        let mut req = new_req(tmp.path().join("pack"), "pack");
        req.shape = Some("training".to_string());
        let err = scaffold(&kit(), &req).unwrap_err();
        assert!(err.to_string().contains("symcourse train new"), "{err}");

        let mut req = new_req(tmp.path().join("write"), "write");
        req.preset = Some("writing".to_string());
        let err = scaffold(&kit(), &req).unwrap_err();
        assert!(err.to_string().contains("symcourse train new"), "{err}");
    }
}
