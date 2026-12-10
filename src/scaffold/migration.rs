// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! `migration-docs/` for `symcourse new`, and the marked block in `.gitignore`.

use std::{
    fs,
    path::{
        Component,
        Path,
    },
};

use super::files::{
    install_copy,
    log,
};
use crate::error::{
    Error,
    Result,
};

const MIG_BEGIN: &str = "# BEGIN symcourse migration-docs";
const MIG_END: &str = "# END symcourse migration-docs";

pub(crate) fn write_migration(template_dir: &Path, outdir: &Path, created: &mut u32, skipped: &mut u32) -> Result<()> {
    log("migration-docs: local only; back the directory up elsewhere");
    install_copy(
        template_dir,
        outdir,
        "shapes/course/migration-docs/README.md.tpl",
        "migration-docs/README.md",
        "",
        created,
        skipped,
    )?;
    install_copy(
        template_dir,
        outdir,
        "shapes/course/migration-docs/gitkeep.tpl",
        "migration-docs/.gitkeep",
        "",
        created,
        skipped,
    )?;
    sync_migration_gitignore(outdir, created, skipped)
}

fn sync_migration_gitignore(outdir: &Path, created: &mut u32, skipped: &mut u32) -> Result<()> {
    let gitkeep = fs::read_to_string(outdir.join("migration-docs/.gitkeep"))?;
    let extras = parse_gitkeep(&gitkeep)?;
    let block = migration_block(&extras);
    let path = outdir.join(".gitignore");
    let existing = if path.is_file() {
        fs::read_to_string(&path)?
    } else {
        String::new()
    };
    let next = upsert_marked_block(&existing, MIG_BEGIN, MIG_END, &block)?;
    if next == existing {
        log("skip (exists): .gitignore migration-docs");
        *skipped += 1;
        return Ok(());
    }
    fs::write(&path, next)?;
    log("updated: .gitignore migration-docs");
    *created += 1;
    Ok(())
}

/// Paths listed in `.gitkeep`, relative to `migration-docs/`.
fn parse_gitkeep(text: &str) -> Result<Vec<String>> {
    let mut paths = Vec::new();
    for raw in text.lines() {
        let line = raw.trim().trim_start_matches('!').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("migration-docs/").unwrap_or(line);
        let rel = check_migration_rel(line)?;
        if rel == "README.md" || rel == ".gitkeep" || paths.iter().any(|p| p == &rel) {
            continue;
        }
        paths.push(rel);
    }
    Ok(paths)
}

fn check_migration_rel(line: &str) -> Result<String> {
    if line.contains('\\') || line.starts_with('/') {
        return Err(Error::Msg(format!("migration-docs/.gitkeep: unsafe path '{line}'")));
    }
    let mut parts = Vec::new();
    for part in Path::new(line).components() {
        match part {
            Component::Normal(name) => {
                let name = name.to_string_lossy();
                if name.contains('*') || name.contains('?') || name.contains('[') {
                    return Err(Error::Msg(format!("migration-docs/.gitkeep: unsafe path '{line}'")));
                }
                parts.push(name.to_string());
            }
            _ => return Err(Error::Msg(format!("migration-docs/.gitkeep: unsafe path '{line}'"))),
        }
    }
    if parts.is_empty() {
        return Err(Error::Msg(format!("migration-docs/.gitkeep: unsafe path '{line}'")));
    }
    Ok(parts.join("/"))
}

fn migration_block(extras: &[String]) -> String {
    let mut lines = vec![
        MIG_BEGIN.to_string(),
        "# Local only. Back this directory up elsewhere.".to_string(),
        "# Track another file by listing it in migration-docs/.gitkeep, then re-run new.".to_string(),
        "migration-docs/**".to_string(),
        "!migration-docs/README.md".to_string(),
        "!migration-docs/.gitkeep".to_string(),
    ];
    let mut seen = Vec::new();
    for rel in extras {
        let path = Path::new(rel);
        let ancestors: Vec<_> = path
            .parent()
            .into_iter()
            .flat_map(|parent| parent.ancestors())
            .collect();
        for dir in ancestors.into_iter().rev() {
            if dir.as_os_str().is_empty() {
                continue;
            }
            let pattern = format!("!migration-docs/{}/", dir.display());
            if !seen.contains(&pattern) {
                seen.push(pattern.clone());
                lines.push(pattern);
            }
        }
        lines.push(format!("!migration-docs/{rel}"));
    }
    lines.push(MIG_END.to_string());
    let mut block = lines.join("\n");
    block.push('\n');
    block
}

pub(crate) fn upsert_marked_block(text: &str, begin: &str, end: &str, block: &str) -> Result<String> {
    let Some(start) = text.find(begin) else {
        let mut out = text.to_string();
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
        out.push_str(block);
        if !block.ends_with('\n') {
            out.push('\n');
        }
        return Ok(out);
    };
    let Some(rel_end) = text[start..].find(end) else {
        return Err(Error::Msg(format!(".gitignore marker is incomplete: {begin}")));
    };
    let mut end_pos = start + rel_end + end.len();
    if text[end_pos..].starts_with('\n') {
        end_pos += 1;
    }
    let mut out = String::new();
    out.push_str(&text[..start]);
    out.push_str(block);
    if !block.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&text[end_pos..]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
    };

    use super::{
        super::course::{
            NewCourse,
            scaffold,
        },
        MIG_BEGIN,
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
    fn default_new_writes_migration_docs() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("bio-101");
        scaffold(&kit(), &new_req(out.clone(), "bio-101")).unwrap();
        assert!(out.join("migration-docs/README.md").is_file());
        assert!(out.join("migration-docs/.gitkeep").is_file());
        let gitignore = fs::read_to_string(out.join(".gitignore")).unwrap();
        assert_eq!(gitignore.matches(MIG_BEGIN).count(), 1, "{gitignore}");
        assert!(gitignore.contains("migration-docs/**"), "{gitignore}");
    }

    #[test]
    fn no_migration_docs_skips_create_and_refresh() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("bio-101");
        let mut req = new_req(out.clone(), "bio-101");
        req.migration_docs = false;
        scaffold(&kit(), &req).unwrap();
        assert!(!out.join("migration-docs").exists());
        let gitignore = fs::read_to_string(out.join(".gitignore")).unwrap();
        assert_eq!(gitignore.matches(MIG_BEGIN).count(), 1, "{gitignore}");
        assert!(gitignore.contains("migration-docs/**"), "{gitignore}");

        req.migration_docs = true;
        scaffold(&kit(), &req).unwrap();
        assert!(out.join("migration-docs/README.md").is_file());
        let mut keep = fs::read_to_string(out.join("migration-docs/.gitkeep")).unwrap();
        keep.push_str("syllabus.pdf\n");
        fs::write(out.join("migration-docs/.gitkeep"), keep).unwrap();
        req.migration_docs = false;
        scaffold(&kit(), &req).unwrap();
        let gitignore = fs::read_to_string(out.join(".gitignore")).unwrap();
        assert!(!gitignore.contains("!migration-docs/syllabus.pdf"), "{gitignore}");
        assert!(out.join("migration-docs/README.md").is_file());

        req.migration_docs = true;
        scaffold(&kit(), &req).unwrap();
        let gitignore = fs::read_to_string(out.join(".gitignore")).unwrap();
        assert!(gitignore.contains("!migration-docs/syllabus.pdf"), "{gitignore}");
    }

    #[test]
    fn migration_tracks_a_path_listed_in_gitkeep() {
        let tmp = tempfile::tempdir().unwrap();
        let out = tmp.path().join("bio-101");
        let req = new_req(out.clone(), "bio-101");
        scaffold(&kit(), &req).unwrap();
        assert!(out.join("migration-docs/README.md").is_file());
        let readme = fs::read_to_string(out.join("migration-docs/README.md")).unwrap();
        assert!(readme.contains("Back it up somewhere else"), "{readme}");
        assert!(readme.contains("`lectures/`"), "{readme}");
        let gitignore = fs::read_to_string(out.join(".gitignore")).unwrap();
        assert_eq!(gitignore.matches(MIG_BEGIN).count(), 1, "{gitignore}");
        assert!(gitignore.contains("migration-docs/**"), "{gitignore}");
        assert!(!gitignore.contains("!migration-docs/syllabus.pdf"), "{gitignore}");

        let mut keep = fs::read_to_string(out.join("migration-docs/.gitkeep")).unwrap();
        keep.push_str("syllabus.pdf\nscans/week-01.pdf\n../secret\n");
        fs::write(out.join("migration-docs/.gitkeep"), &keep).unwrap();
        let err = scaffold(&kit(), &req).unwrap_err();
        assert!(err.to_string().contains("unsafe path"), "{err}");

        keep = fs::read_to_string(out.join("migration-docs/.gitkeep")).unwrap();
        let keep = keep.replace("../secret\n", "");
        fs::write(out.join("migration-docs/.gitkeep"), keep).unwrap();
        let before = fs::read_to_string(out.join("migration-docs/README.md")).unwrap();
        scaffold(&kit(), &req).unwrap();
        let gitignore = fs::read_to_string(out.join(".gitignore")).unwrap();
        assert_eq!(gitignore.matches(MIG_BEGIN).count(), 1, "{gitignore}");
        assert!(gitignore.contains("!migration-docs/syllabus.pdf"), "{gitignore}");
        assert!(gitignore.contains("!migration-docs/scans/"), "{gitignore}");
        assert!(gitignore.contains("!migration-docs/scans/week-01.pdf"), "{gitignore}");
        assert_eq!(
            fs::read_to_string(out.join("migration-docs/README.md")).unwrap(),
            before
        );
        scaffold(&kit(), &req).unwrap();
        assert_eq!(
            fs::read_to_string(out.join(".gitignore"))
                .unwrap()
                .matches(MIG_BEGIN)
                .count(),
            1
        );
    }
}
