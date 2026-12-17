// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Opt-in assignment folders. `symcourse new` does not write these.

use std::{
    collections::BTreeMap,
    path::Path,
};

use super::files::{
    install_file,
    log,
};
use crate::{
    assets::is_root,
    error::{
        Error,
        Result,
    },
};

const DEFAULT_LMS: &str = "the course LMS";
const KNOWN: &str = "labs, checkpoints, projects";

#[derive(Debug)]
struct Kind {
    name: &'static str,
    src: &'static str,
    dest: &'static str,
}

const KINDS: &[Kind] = &[
    Kind {
        name: "labs",
        src: "shapes/course/assignments/labs/lab.md.tpl",
        dest: "assignments/labs/lab.md",
    },
    Kind {
        name: "checkpoints",
        src: "shapes/course/assignments/checkpoints/checkpoint.md.tpl",
        dest: "assignments/checkpoints/checkpoint.md",
    },
    Kind {
        name: "projects",
        src: "shapes/course/assignments/project/brief.md.tpl",
        dest: "assignments/project/brief.md",
    },
];

pub struct AddAssignments {
    pub dir: std::path::PathBuf,
    pub assignments: String,
    pub lms: Option<String>,
}

pub fn add_assignments(root: &Path, req: &AddAssignments) -> Result<()> {
    let kinds = parse_kinds(&req.assignments)?;
    if is_root(&req.dir) {
        let shown = std::fs::canonicalize(&req.dir).unwrap_or_else(|_| req.dir.clone());
        return Err(Error::KitRoot(shown));
    }
    if !req.dir.is_dir() {
        return Err(Error::Msg(format!("course directory not found: {}", req.dir.display())));
    }
    if !req.dir.join("assignments/README.md").is_file() {
        return Err(Error::Msg(format!(
            "course assignments/README.md not found in {} (run symcourse new first)",
            req.dir.display()
        )));
    }

    let lms = req
        .lms
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_LMS);
    let mut vars = BTreeMap::new();
    vars.insert("LMS".to_string(), lms.to_string());

    let template_dir = root.join("templates");
    let mut created = 0u32;
    let mut skipped = 0u32;
    for kind in kinds {
        install_file(
            &template_dir,
            &req.dir,
            kind.src,
            kind.dest,
            &vars,
            &mut created,
            &mut skipped,
        )?;
    }
    log(&format!("Done. created={created} skipped={skipped}"));
    Ok(())
}

fn parse_kinds(raw: &str) -> Result<Vec<&'static Kind>> {
    if raw.trim().is_empty() {
        return Err(missing_kind());
    }
    let mut chosen: Vec<&Kind> = Vec::new();
    for token in raw.split(',') {
        let token = token.trim();
        if token.is_empty() {
            return Err(missing_kind());
        }
        let Some(kind) = KINDS.iter().find(|kind| kind.name == token) else {
            return Err(Error::UnknownId {
                kind: "assignments",
                ident: token.to_string(),
                known: KNOWN.to_string(),
            });
        };
        if !chosen.iter().any(|item| item.name == kind.name) {
            chosen.push(kind);
        }
    }
    Ok(chosen)
}

fn missing_kind() -> Error {
    Error::Msg(format!("--assignments needs one or more of {KNOWN}"))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
    };

    use super::*;
    use crate::scaffold::{
        NewCourse,
        scaffold,
    };

    fn kit() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn course(dir: &Path) {
        scaffold(
            &kit(),
            &NewCourse {
                course_name: "bio-101".to_string(),
                outdir: dir.to_path_buf(),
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
    }

    #[test]
    fn parses_a_list_and_rejects_unknown_or_empty() {
        let kinds = parse_kinds("projects, labs,labs").unwrap();
        assert_eq!(kinds.len(), 2);
        assert_eq!(kinds[0].name, "projects");
        assert_eq!(kinds[1].name, "labs");
        let err = parse_kinds("quizzes").unwrap_err();
        assert!(err.to_string().contains("unknown --assignments 'quizzes'"), "{err}");
        assert!(err.to_string().contains("labs, checkpoints, projects"), "{err}");
        assert!(parse_kinds("").unwrap_err().to_string().contains("--assignments"));
        assert!(parse_kinds("labs,").unwrap_err().to_string().contains("--assignments"));
        assert!(parse_kinds("labs, checkpoints").is_ok());
    }

    #[test]
    fn add_writes_the_requested_stubs_and_skips_a_second_run() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("bio-101");
        course(&dir);
        assert!(!dir.join("assignments/labs/lab.md").exists());
        assert!(!dir.join("assignments/project/brief.md").exists());
        let projects = fs::read_to_string(dir.join("docs/projects/README.md")).unwrap();

        add_assignments(
            &kit(),
            &AddAssignments {
                dir: dir.clone(),
                assignments: "labs,checkpoints,projects".to_string(),
                lms: Some("Canvas".to_string()),
            },
        )
        .unwrap();
        let lab = fs::read_to_string(dir.join("assignments/labs/lab.md")).unwrap();
        assert!(lab.contains("Canvas"), "{lab}");
        assert!(lab.contains("Do not put calendar due dates"), "{lab}");
        let checkpoint = fs::read_to_string(dir.join("assignments/checkpoints/checkpoint.md")).unwrap();
        assert!(checkpoint.contains("lectures/module-NN/session.md"), "{checkpoint}");
        let brief = fs::read_to_string(dir.join("assignments/project/brief.md")).unwrap();
        assert!(brief.contains("docs/projects/"), "{brief}");
        assert_eq!(
            fs::read_to_string(dir.join("docs/projects/README.md")).unwrap(),
            projects
        );

        fs::write(dir.join("assignments/labs/lab.md"), "keep-me\n").unwrap();
        add_assignments(
            &kit(),
            &AddAssignments {
                dir: dir.clone(),
                assignments: "labs".to_string(),
                lms: None,
            },
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("assignments/labs/lab.md")).unwrap(),
            "keep-me\n"
        );
    }

    #[test]
    fn add_refuses_a_directory_that_is_not_a_course() {
        let tmp = tempfile::tempdir().unwrap();
        let err = add_assignments(
            &kit(),
            &AddAssignments {
                dir: tmp.path().to_path_buf(),
                assignments: "labs".to_string(),
                lms: None,
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("assignments/README.md"), "{err}");

        let err = add_assignments(
            &kit(),
            &AddAssignments {
                dir: kit(),
                assignments: "labs".to_string(),
                lms: None,
            },
        )
        .unwrap_err();
        assert!(err.to_string().contains("symcourse checkout"), "{err}");
    }
}
