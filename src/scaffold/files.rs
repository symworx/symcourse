// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Copy catalog templates into a destination. Existing files are skipped.

use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::Path,
    process::{
        Command,
        Stdio,
    },
};

use crate::{
    catalog::{
        ItemKind,
        Resolved,
    },
    error::{
        Error,
        Result,
    },
};

pub(crate) fn log(msg: &str) {
    println!(">>> {msg}");
}

pub(crate) fn warn(msg: &str) {
    eprintln!("warning: {msg}");
}

pub(crate) fn init_git(outdir: &Path) -> Result<()> {
    git_init(outdir, Some("worx"))
}

/// A training pack uses the machine's `init.defaultBranch`.
pub(crate) fn init_git_local(outdir: &Path) -> Result<()> {
    git_init(outdir, None)
}

fn git_init(outdir: &Path, branch: Option<&str>) -> Result<()> {
    if outdir.join(".git").is_dir() {
        return Ok(());
    }
    let mut command = Command::new("git");
    command.arg("-C").arg(outdir);
    if branch.is_none() {
        command.arg("-c").arg("advice.defaultBranchName=false");
    }
    command.arg("init").stdout(Stdio::null());
    if let Some(branch) = branch {
        command.arg("-b").arg(branch);
    }
    let status = command.status()?;
    if !status.success() {
        return Err(Error::Msg(format!("git init failed ({status})")));
    }
    match branch {
        Some(branch) => log(&format!("git init (default branch {branch})")),
        None => log("git init"),
    }
    Ok(())
}

pub(crate) fn materialize(
    template_dir: &Path,
    outdir: &Path,
    resolved: &Resolved,
    vars: &BTreeMap<String, String>,
) -> Result<(u32, u32)> {
    let mut created = 0u32;
    let mut skipped = 0u32;
    for dir in &resolved.dirs {
        fs::create_dir_all(outdir.join(dir))?;
    }
    for item in &resolved.items {
        match item.kind {
            ItemKind::File => {
                install_file(
                    template_dir,
                    outdir,
                    &item.src,
                    &item.dest,
                    vars,
                    &mut created,
                    &mut skipped,
                )?;
            }
            ItemKind::Copy => install_copy(
                template_dir,
                outdir,
                &item.src,
                &item.dest,
                &item.mode,
                &mut created,
                &mut skipped,
            )?,
            ItemKind::Append => {
                append_fragment(template_dir, outdir, &item.src, &item.dest, &mut created, &mut skipped)?;
            }
            ItemKind::Keep => keep_file(outdir, &item.dest, &mut created, &mut skipped)?,
        }
    }
    Ok((created, skipped))
}

fn render(text: &str, vars: &BTreeMap<String, String>) -> String {
    let mut keys: Vec<&String> = vars.keys().collect();
    keys.sort_by_key(|key| std::cmp::Reverse(key.len()));
    let mut text = text.to_string();
    for key in keys {
        let needle = format!("__{key}__");
        if let Some(value) = vars.get(key) {
            text = text.replace(&needle, value);
        }
    }
    text
}

pub(crate) fn install_file(
    template_dir: &Path,
    outdir: &Path,
    src_rel: &str,
    dest_rel: &str,
    vars: &BTreeMap<String, String>,
    created: &mut u32,
    skipped: &mut u32,
) -> Result<()> {
    let src = template_dir.join(src_rel);
    let dest = outdir.join(dest_rel);
    if !src.is_file() {
        return Err(Error::MissingTemplate(src_rel.to_string()));
    }
    if dest.exists() {
        log(&format!("skip (exists): {dest_rel}"));
        *skipped += 1;
        return Ok(());
    }
    let text = fs::read_to_string(&src)?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&dest, render(&text, vars))?;
    log(&format!("created: {dest_rel}"));
    *created += 1;
    Ok(())
}

pub(crate) fn install_copy(
    template_dir: &Path,
    outdir: &Path,
    src_rel: &str,
    dest_rel: &str,
    mode: &str,
    created: &mut u32,
    skipped: &mut u32,
) -> Result<()> {
    let src = template_dir.join(src_rel);
    let dest = outdir.join(dest_rel);
    if !src.is_file() {
        return Err(Error::MissingTemplate(src_rel.to_string()));
    }
    if dest.exists() {
        log(&format!("skip (exists): {dest_rel}"));
        *skipped += 1;
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(&src, &dest)?;
    if mode == "exec" {
        make_exec(&dest)?;
    }
    log(&format!("created: {dest_rel}"));
    *created += 1;
    Ok(())
}

fn append_fragment(
    template_dir: &Path,
    outdir: &Path,
    src_rel: &str,
    dest_rel: &str,
    created: &mut u32,
    skipped: &mut u32,
) -> Result<()> {
    let src = template_dir.join(src_rel);
    let dest = outdir.join(dest_rel);
    if !src.is_file() {
        return Err(Error::MissingTemplate(src_rel.to_string()));
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    if dest.is_file() {
        let existing = fs::read(&dest)?;
        if existing
            .windows(b"BEGIN symcourse runtime uv".len())
            .any(|w| w == b"BEGIN symcourse runtime uv")
        {
            log(&format!("skip (exists): {dest_rel} runtime fragment"));
            *skipped += 1;
            return Ok(());
        }
    }
    let mut file = fs::OpenOptions::new().create(true).append(true).open(&dest)?;
    file.write_all(b"\n")?;
    file.write_all(&fs::read(src)?)?;
    log(&format!("appended: {dest_rel} ← {src_rel}"));
    *created += 1;
    Ok(())
}

fn keep_file(outdir: &Path, dest_rel: &str, created: &mut u32, skipped: &mut u32) -> Result<()> {
    let dest = outdir.join(dest_rel);
    if dest.exists() {
        log(&format!("skip (exists): {dest_rel}"));
        *skipped += 1;
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&dest, "")?;
    log(&format!("created: {dest_rel}"));
    *created += 1;
    Ok(())
}

#[cfg(unix)]
pub(crate) fn make_exec(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_mode(perms.mode() | 0o111);
    fs::set_permissions(path, perms)?;
    Ok(())
}

#[cfg(not(unix))]
pub(crate) fn make_exec(_path: &Path) -> Result<()> {
    Ok(())
}
