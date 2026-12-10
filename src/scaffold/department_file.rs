// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! `create`, `edit`, and `delete` for a local department.yml. The stock template stays put.

use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
    process::Command,
};

use super::files::log;
use crate::{
    assets::is_root,
    error::{
        Error,
        Result,
    },
};

pub fn create_department(root: &Path, dest: &Path) -> Result<PathBuf> {
    let src = root.join("templates/department.yml");
    if !src.is_file() {
        return Err(Error::MissingTemplate(src.display().to_string()));
    }
    let dest = department_file(dest);
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() && parent.exists() && is_root(parent) {
            let shown = fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
            return Err(Error::KitRoot(shown));
        }
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    refuse_stock_department(root, &dest)?;
    if dest.exists() {
        log(&format!("skip (exists): {}", dest.display()));
        log("department.yml was not replaced. Edit it with `symcourse edit department`, then pass --department.");
        return Ok(dest);
    }
    fs::copy(&src, &dest)?;
    log(&format!("created: {}", dest.display()));
    log("Edit slug, name, org, runtime, and course_numbers.");
    log(&format!(
        "Then: symcourse new <name> . --course-number \"...\" --course-title \"...\" --department {}",
        dest.display()
    ));
    Ok(dest)
}

pub fn edit_department(root: &Path, dest: &Path) -> Result<()> {
    let editor = std::env::var("VISUAL")
        .ok()
        .filter(|value| !value.is_empty())
        .or_else(|| std::env::var("EDITOR").ok().filter(|value| !value.is_empty()));
    edit_department_with(root, dest, editor.as_deref())
}

fn edit_department_with(root: &Path, dest: &Path, editor: Option<&str>) -> Result<()> {
    let dest = department_file(dest);
    if !dest.is_file() {
        return Err(Error::DepartmentMissing(dest));
    }
    refuse_stock_department(root, &dest)?;
    let Some(editor) = editor.filter(|value| !value.is_empty()) else {
        log(&format!(
            "No VISUAL or EDITOR. Edit {} then pass --department.",
            dest.display()
        ));
        return Ok(());
    };
    let status = Command::new(editor).arg(&dest).status()?;
    if !status.success() {
        return Err(Error::Msg(format!("editor failed ({status})")));
    }
    log(&format!("edited: {}", dest.display()));
    Ok(())
}

pub fn delete_department(root: &Path, dest: &Path) -> Result<()> {
    let dest = department_file(dest);
    if !dest.is_file() {
        return Err(Error::DepartmentMissing(dest));
    }
    refuse_stock_department(root, &dest)?;
    fs::remove_file(&dest)?;
    log(&format!("deleted: {}", dest.display()));
    Ok(())
}

fn department_file(dest: &Path) -> PathBuf {
    if dest.is_dir() {
        dest.join("department.yml")
    } else {
        dest.to_path_buf()
    }
}

fn refuse_stock_department(root: &Path, dest: &Path) -> Result<()> {
    let stock = root.join("templates/department.yml");
    let dest_canon = fs::canonicalize(dest).unwrap_or_else(|_| dest.to_path_buf());
    let stock_canon = fs::canonicalize(&stock).unwrap_or(stock);
    if dest_canon == stock_canon {
        return Err(Error::Msg(
            "refusing to change the stock department template; `symcourse create department` writes a copy".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
    };

    use super::*;

    fn kit() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn edit_and_delete_a_department_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let created = create_department(&kit(), tmp.path()).unwrap();
        let editor = tmp.path().join("editor.sh");
        fs::write(&editor, "#!/bin/sh\nprintf '\\n# edited\\n' >> \"$1\"\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&editor).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&editor, perms).unwrap();
        }
        edit_department_with(&kit(), &created, Some(editor.to_str().unwrap())).unwrap();
        let text = fs::read_to_string(&created).unwrap();
        assert!(text.contains("# edited"), "{text}");

        delete_department(&kit(), &created).unwrap();
        assert!(!created.exists());
        let err = delete_department(&kit(), &created).unwrap_err();
        assert!(err.to_string().contains("not found"), "{err}");

        let err = edit_department_with(&kit(), &kit().join("templates/department.yml"), Some("/bin/true")).unwrap_err();
        assert!(err.to_string().contains("stock department template"), "{err}");
        let err = delete_department(&kit(), &kit().join("templates/department.yml")).unwrap_err();
        assert!(err.to_string().contains("stock department template"), "{err}");
    }
}
