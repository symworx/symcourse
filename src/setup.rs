// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! `symcourse setup`. Arrow keys on a terminal; the direct commands otherwise.

use std::{
    io::{
        self,
        BufRead,
        IsTerminal,
        Write,
    },
    path::{
        Path,
        PathBuf,
    },
};

use crate::{
    catalog::Catalog,
    departments::{
        self,
        default_department_file,
    },
    error::{
        Error,
        Result,
    },
    scaffold::{
        self,
        AddAssignments,
        NewCourse,
    },
    term_menu::{
        self,
        Choice,
        MenuFail,
    },
    train::{
        self,
        NewPack,
    },
};

const START: [&str; 3] = ["course", "training pack", "quit"];
const COURSE_START: [&str; 3] = ["new course", "department file", "back"];

enum Flow {
    Continue,
    Stop,
}

enum CourseGate {
    Proceed(Option<PathBuf>),
    Back,
    Stop,
}

struct CourseAnswers {
    name: String,
    number: String,
    title: String,
    /// Empty means a plain course.
    preset: String,
}

pub fn run(root: &Path, cwd: &Path) -> Result<()> {
    let department = existing_department();
    let stdin_tty = io::stdin().is_terminal();
    let stdout_tty = io::stdout().is_terminal();
    if stdin_tty && stdout_tty && term_menu::raw_mode_works() {
        return run_arrows(root, cwd, department.as_deref());
    }
    run_lines(
        root,
        cwd,
        department.as_deref(),
        stdin_tty && stdout_tty,
        &mut io::stdin().lock(),
        &mut io::stdout(),
    )
}

fn existing_department() -> Option<PathBuf> {
    let path = default_department_file().ok()?;
    path.is_file().then_some(path)
}

pub(crate) fn run_lines(
    root: &Path,
    cwd: &Path,
    department: Option<&Path>,
    interactive: bool,
    reader: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<()> {
    let presets = course_presets(root)?;
    if !interactive {
        return print_shortcuts(out, cwd, department, &presets);
    }
    if is_course(cwd) {
        return assignments_lines(root, cwd, None, reader, out).map(|_| ());
    }
    write_intro(out)?;
    loop {
        for action in START {
            writeln!(out, "{action}")?;
        }
        let choice = match prompt(out, reader, "> ")? {
            None => return Ok(()),
            Some(value) => value.to_ascii_lowercase(),
        };
        let flow = match choice.as_str() {
            "course" => course_lines(root, cwd, department, &presets, reader, out)?,
            "pack" | "training pack" => pack_lines(root, cwd, reader, out)?,
            "quit" | "q" | "" => return Ok(()),
            other => {
                writeln!(out, "choose course, training pack, or quit (got '{other}')")?;
                Flow::Continue
            }
        };
        if matches!(flow, Flow::Stop) {
            return Ok(());
        }
    }
}

fn run_arrows(root: &Path, cwd: &Path, department: Option<&Path>) -> Result<()> {
    let presets = course_presets(root)?;
    if is_course(cwd) {
        let mut reader = io::stdin().lock();
        let mut out = io::stdout();
        return assignments_lines(root, cwd, None, &mut reader, &mut out).map(|_| ());
    }
    {
        let mut out = io::stdout();
        write_intro(&mut out)?;
        writeln!(out, "Arrow keys move. Enter selects. q or Ctrl-C quits.")?;
        writeln!(out)?;
    }
    loop {
        let choice = {
            let mut out = io::stdout();
            match term_menu::select_index(&mut out, &START).map_err(menu_error)? {
                Choice::Chosen(index) => START[index],
                Choice::Back | Choice::Quit => return Ok(()),
            }
        };
        let flow = match choice {
            "course" => course_arrows(root, cwd, department, &presets)?,
            "training pack" => pack_arrows(root, cwd)?,
            "quit" => return Ok(()),
            _ => Flow::Continue,
        };
        if matches!(flow, Flow::Stop) {
            return Ok(());
        }
    }
}

fn write_intro(out: &mut impl Write) -> Result<()> {
    writeln!(out, "Setup writes a course or a training pack.")?;
    writeln!(
        out,
        "Direct commands: symcourse new, symcourse train new, symcourse add."
    )?;
    writeln!(out)?;
    Ok(())
}

fn write_department_note(out: &mut impl Write, department: Option<&Path>) -> Result<()> {
    let Some(path) = department else {
        return Ok(());
    };
    writeln!(out, "Department file: {}", path.display())?;
    writeln!(out, "Course numbers must match that file.")?;
    writeln!(out)?;
    Ok(())
}

fn print_shortcuts(out: &mut impl Write, cwd: &Path, department: Option<&Path>, presets: &[String]) -> Result<()> {
    if is_course(cwd) {
        writeln!(out, "Course: {}", cwd.display())?;
        writeln!(
            out,
            "assignments: symcourse add --assignments labs,checkpoints,projects"
        )?;
        return Ok(());
    }
    let department_flag = department.map(|path| format!(" --department {}", quote(&path.display().to_string())));
    let department_flag = department_flag.as_deref().unwrap_or("");
    writeln!(
        out,
        "course:      symcourse new <name> --course-number \"...\" --course-title \"...\"{department_flag}"
    )?;
    for preset in presets {
        writeln!(
            out,
            "preset:      symcourse new <name> --preset {preset} --course-number \"...\" --course-title \"...\"{department_flag}"
        )?;
    }
    writeln!(out, "pack:        symcourse train new <name> --title \"...\"")?;
    writeln!(out, "department:  symcourse departments")?;
    Ok(())
}

fn course_lines(
    root: &Path,
    cwd: &Path,
    department: Option<&Path>,
    presets: &[String],
    reader: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<Flow> {
    let department = match course_gate_lines(root, department.map(Path::to_path_buf), reader, out)? {
        CourseGate::Proceed(path) => path,
        CourseGate::Back => return Ok(Flow::Continue),
        CourseGate::Stop => return Ok(Flow::Stop),
    };
    let Some(name) = prompt_required(out, reader, "Directory name")? else {
        return Ok(Flow::Stop);
    };
    let Some(number) = prompt_required(out, reader, "Course number")? else {
        return Ok(Flow::Stop);
    };
    let Some(title) = prompt_required(out, reader, "Course title")? else {
        return Ok(Flow::Stop);
    };
    let preset = match choose_preset_lines(out, reader, presets)? {
        None => return Ok(Flow::Stop),
        Some(None) => return Ok(Flow::Continue),
        Some(Some(preset)) => preset,
    };
    finish_course(
        root,
        cwd,
        department.as_deref(),
        &CourseAnswers {
            name,
            number,
            title,
            preset,
        },
        reader,
        out,
    )
}

fn course_arrows(root: &Path, cwd: &Path, department: Option<&Path>, presets: &[String]) -> Result<Flow> {
    let department = match course_gate_arrows(root, department.map(Path::to_path_buf))? {
        CourseGate::Proceed(path) => path,
        CourseGate::Back => return Ok(Flow::Continue),
        CourseGate::Stop => return Ok(Flow::Stop),
    };
    let (name, number, title) = {
        let mut reader = io::stdin().lock();
        let mut out = io::stdout();
        let Some(name) = prompt_required(&mut out, &mut reader, "Directory name")? else {
            return Ok(Flow::Stop);
        };
        let Some(number) = prompt_required(&mut out, &mut reader, "Course number")? else {
            return Ok(Flow::Stop);
        };
        let Some(title) = prompt_required(&mut out, &mut reader, "Course title")? else {
            return Ok(Flow::Stop);
        };
        (name, number, title)
    };
    let preset = {
        let mut out = io::stdout();
        match choose_preset_arrows(&mut out, presets)? {
            None => return Ok(Flow::Stop),
            Some(None) => return Ok(Flow::Continue),
            Some(Some(preset)) => preset,
        }
    };
    let mut reader = io::stdin().lock();
    let mut out = io::stdout();
    finish_course(
        root,
        cwd,
        department.as_deref(),
        &CourseAnswers {
            name,
            number,
            title,
            preset,
        },
        &mut reader,
        &mut out,
    )
}

fn course_gate_lines(
    root: &Path,
    mut department: Option<PathBuf>,
    reader: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<CourseGate> {
    loop {
        write_department_note(out, department.as_deref())?;
        for action in COURSE_START {
            writeln!(out, "{action}")?;
        }
        let choice = match prompt(out, reader, "> ")? {
            None => return Ok(CourseGate::Stop),
            Some(value) => value.to_ascii_lowercase(),
        };
        match choice.as_str() {
            "new course" | "new" | "course" => return Ok(CourseGate::Proceed(department)),
            "department" | "department file" => {
                open_department(root, out)?;
                department = existing_department();
            }
            "back" | "b" | "quit" | "q" | "" => return Ok(CourseGate::Back),
            other => writeln!(out, "choose new course, department file, or back (got '{other}')")?,
        }
    }
}

fn course_gate_arrows(root: &Path, mut department: Option<PathBuf>) -> Result<CourseGate> {
    loop {
        let choice = {
            let mut out = io::stdout();
            write_department_note(&mut out, department.as_deref())?;
            match term_menu::select_index(&mut out, &COURSE_START).map_err(menu_error)? {
                Choice::Chosen(index) => COURSE_START[index],
                Choice::Back => return Ok(CourseGate::Back),
                Choice::Quit => return Ok(CourseGate::Stop),
            }
        };
        match choice {
            "new course" => return Ok(CourseGate::Proceed(department)),
            "department file" => {
                let dest = default_department_file()?;
                departments::run(root, &dest)?;
                department = existing_department();
            }
            _ => return Ok(CourseGate::Back),
        }
    }
}

/// `Ok(None)` is EOF. `Ok(Some(None))` returns to the first menu.
fn choose_preset_lines(
    out: &mut impl Write,
    reader: &mut impl BufRead,
    presets: &[String],
) -> Result<Option<Option<String>>> {
    let items = preset_items(presets);
    loop {
        for item in &items {
            writeln!(out, "{item}")?;
        }
        let choice = match prompt(out, reader, "> ")? {
            None => return Ok(None),
            Some(value) => value.to_ascii_lowercase(),
        };
        if choice == "quit" || choice == "q" || choice.is_empty() {
            return Ok(Some(None));
        }
        if choice == "plain" || choice == "plain course" {
            return Ok(Some(Some(String::new())));
        }
        if let Some(preset) = presets.iter().find(|preset| preset.eq_ignore_ascii_case(&choice)) {
            return Ok(Some(Some(preset.clone())));
        }
        writeln!(out, "choose plain course, a preset, or quit (got '{choice}')")?;
    }
}

fn choose_preset_arrows(out: &mut impl Write, presets: &[String]) -> Result<Option<Option<String>>> {
    let items = preset_items(presets);
    match term_menu::select_index(out, &items).map_err(menu_error)? {
        Choice::Chosen(0) => Ok(Some(Some(String::new()))),
        Choice::Chosen(index) if index + 1 == items.len() => Ok(Some(None)),
        Choice::Chosen(index) => Ok(Some(Some(presets[index - 1].clone()))),
        Choice::Back => Ok(Some(None)),
        Choice::Quit => Ok(None),
    }
}

fn preset_items(presets: &[String]) -> Vec<String> {
    let mut items = vec!["plain course".to_string()];
    items.extend(presets.iter().cloned());
    items.push("quit".to_string());
    items
}

fn finish_course(
    root: &Path,
    cwd: &Path,
    department: Option<&Path>,
    course: &CourseAnswers,
    reader: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<Flow> {
    let preset = (!course.preset.is_empty()).then(|| course.preset.clone());
    let outdir = cwd.join(&course.name);
    let result = scaffold::scaffold(
        root,
        &NewCourse {
            course_name: course.name.clone(),
            outdir: outdir.clone(),
            course_number: course.number.clone(),
            course_title: course.title.clone(),
            shape: None,
            runtime: None,
            org: None,
            preset,
            lms: None,
            github_org: None,
            with_pages: false,
            with_agents: true,
            adapters: None,
            migration_docs: true,
            department: department.map(Path::to_path_buf),
        },
    );
    if let Err(err) = result {
        writeln!(out, "error: {err}")?;
        return Ok(Flow::Continue);
    }
    writeln!(out, ">>> {}", course_command(course, department))?;
    assignments_lines(root, &outdir, Some(&course.name), reader, out)
}

fn pack_lines(root: &Path, cwd: &Path, reader: &mut impl BufRead, out: &mut impl Write) -> Result<Flow> {
    let Some(name) = prompt_required(out, reader, "Directory name")? else {
        return Ok(Flow::Stop);
    };
    let Some(title) = prompt_required(out, reader, "Title")? else {
        return Ok(Flow::Stop);
    };
    finish_pack(root, cwd, &name, &title, out)?;
    Ok(Flow::Continue)
}

fn pack_arrows(root: &Path, cwd: &Path) -> Result<Flow> {
    let mut reader = io::stdin().lock();
    let mut out = io::stdout();
    pack_lines(root, cwd, &mut reader, &mut out)
}

fn finish_pack(root: &Path, cwd: &Path, name: &str, title: &str, out: &mut impl Write) -> Result<()> {
    let result = train::new_pack(
        root,
        &NewPack {
            name: name.to_string(),
            outdir: cwd.join(name),
            title: title.to_string(),
            runtime: None,
            preset: None,
            github_org: None,
        },
    );
    if let Err(err) = result {
        writeln!(out, "error: {err}")?;
        return Ok(());
    }
    writeln!(out, ">>> {}", pack_command(name, title))?;
    Ok(())
}

fn assignments_lines(
    root: &Path,
    dir: &Path,
    course_name: Option<&str>,
    reader: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<Flow> {
    if course_name.is_none() {
        writeln!(out, "Assignment folders for {}", dir.display())?;
        writeln!(
            out,
            "Direct command: symcourse add --assignments labs,checkpoints,projects"
        )?;
        writeln!(out)?;
    }
    let Some(kinds) = ask_assignments(out, reader)? else {
        return Ok(Flow::Stop);
    };
    if kinds.is_empty() {
        return Ok(Flow::Continue);
    }
    let joined = kinds.join(",");
    let result = scaffold::add_assignments(
        root,
        &AddAssignments {
            dir: dir.to_path_buf(),
            assignments: joined.clone(),
            lms: None,
        },
    );
    if let Err(err) = result {
        writeln!(out, "error: {err}")?;
        return Ok(Flow::Continue);
    }
    let command = match course_name {
        Some(name) => format!("symcourse add --assignments {joined} {name}"),
        None => format!("symcourse add --assignments {joined}"),
    };
    writeln!(out, ">>> {command}")?;
    Ok(Flow::Continue)
}

fn ask_assignments(out: &mut impl Write, reader: &mut impl BufRead) -> Result<Option<Vec<&'static str>>> {
    let questions = [
        ("Add labs?", "labs"),
        ("Add checkpoints?", "checkpoints"),
        ("Add projects?", "projects"),
    ];
    let mut chosen = Vec::new();
    for (label, name) in questions {
        match confirm(out, reader, label)? {
            None => {
                if chosen.is_empty() {
                    return Ok(None);
                }
                return Ok(Some(chosen));
            }
            Some(true) => chosen.push(name),
            Some(false) => {}
        }
    }
    Ok(Some(chosen))
}

fn open_department(root: &Path, out: &mut impl Write) -> Result<()> {
    match default_department_file() {
        Ok(dest) => {
            if let Err(err) = departments::run(root, &dest) {
                writeln!(out, "error: {err}")?;
            }
        }
        Err(err) => writeln!(out, "error: {err}")?,
    }
    Ok(())
}

fn confirm(out: &mut impl Write, reader: &mut impl BufRead, label: &str) -> Result<Option<bool>> {
    let answer = match prompt(out, reader, &format!("{label} [y/N] "))? {
        None => return Ok(None),
        Some(value) => value.to_ascii_lowercase(),
    };
    Ok(Some(matches!(answer.as_str(), "y" | "yes")))
}

fn prompt_required(out: &mut impl Write, reader: &mut impl BufRead, label: &str) -> Result<Option<String>> {
    loop {
        match prompt(out, reader, &format!("{label}: "))? {
            None => return Ok(None),
            Some(value) if !value.is_empty() => return Ok(Some(value)),
            Some(_) => writeln!(out, "{label} is required")?,
        }
    }
}

fn prompt(out: &mut impl Write, reader: &mut impl BufRead, label: &str) -> Result<Option<String>> {
    write!(out, "{label}")?;
    out.flush()?;
    let mut line = String::new();
    if reader.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(line.trim().to_string()))
}

fn is_course(cwd: &Path) -> bool {
    cwd.join("assignments/README.md").is_file()
}

fn course_presets(root: &Path) -> Result<Vec<String>> {
    Ok(Catalog::load(&root.join("catalog.yaml"))?.course_preset_names())
}

fn course_command(course: &CourseAnswers, department: Option<&Path>) -> String {
    let mut parts = vec!["symcourse".to_string(), "new".to_string(), course.name.clone()];
    if !course.preset.is_empty() {
        parts.push("--preset".into());
        parts.push(course.preset.clone());
    }
    parts.push("--course-number".into());
    parts.push(quote(&course.number));
    parts.push("--course-title".into());
    parts.push(quote(&course.title));
    if let Some(path) = department {
        parts.push("--department".into());
        parts.push(quote(&path.display().to_string()));
    }
    parts.join(" ")
}

fn pack_command(name: &str, title: &str) -> String {
    format!("symcourse train new {name} --title {}", quote(title))
}

fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn menu_error(err: MenuFail) -> Error {
    match err {
        MenuFail::NotATerminal => Error::Msg("terminal raw mode unavailable".into()),
        MenuFail::Io(err) => Error::Io(err),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        io::Cursor,
        path::PathBuf,
    };

    use super::*;
    use crate::scaffold::NewCourse;

    fn kit() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn lines(cwd: &Path, department: Option<&Path>, input: &str) -> String {
        let mut reader = Cursor::new(input);
        let mut out = Vec::new();
        run_lines(&kit(), cwd, department, true, &mut reader, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn plain_setup_prints_commands_and_exits() {
        let tmp = tempfile::tempdir().unwrap();
        let mut reader = Cursor::new("course\n");
        let mut out = Vec::new();
        run_lines(&kit(), tmp.path(), None, false, &mut reader, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains("course:      symcourse new <name> --course-number \"...\""),
            "{text}"
        );
        assert!(text.contains("--preset informatics"), "{text}");
        assert!(!text.contains("preset writing"), "{text}");
        assert!(text.contains("pack:        symcourse train new <name>"), "{text}");
        assert!(text.contains("department:  symcourse departments"), "{text}");
        assert!(!text.contains("symcourse add"), "{text}");
        assert!(!text.contains("Directory name"), "{text}");
    }

    #[test]
    fn plain_setup_inside_a_course_prints_only_add() {
        let tmp = tempfile::tempdir().unwrap();
        let course = tmp.path().join("bio-101");
        fs::create_dir_all(course.join("assignments")).unwrap();
        fs::write(course.join("assignments/README.md"), "# Assignments\n").unwrap();
        let mut reader = Cursor::new("");
        let mut out = Vec::new();
        run_lines(&kit(), &course, None, false, &mut reader, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains("assignments: symcourse add --assignments labs,checkpoints,projects"),
            "{text}"
        );
        assert!(!text.contains("symcourse new"), "{text}");
    }

    #[test]
    fn line_menu_rejects_unknown_then_quits() {
        let tmp = tempfile::tempdir().unwrap();
        let text = lines(tmp.path(), None, "create\nquit\n");
        assert!(
            text.contains("choose course, training pack, or quit (got 'create')"),
            "{text}"
        );
    }

    #[test]
    fn line_course_writes_the_plain_course_and_one_lab() {
        let tmp = tempfile::tempdir().unwrap();
        let text = lines(
            tmp.path(),
            None,
            "course\nnew course\n\nbio-101\nBIO 101\nIntro Biology\nplain\ny\nn\nn\n",
        );
        let course = tmp.path().join("bio-101");
        assert!(course.join("assignments/README.md").is_file(), "{text}");
        assert!(course.join("assignments/labs/lab.md").is_file(), "{text}");
        assert!(!course.join("assignments/checkpoints/checkpoint.md").exists());
        assert!(!course.join("assignments/project/brief.md").exists());
        assert!(text.contains("Directory name is required"), "{text}");
        assert!(
            text.contains(">>> symcourse new bio-101 --course-number \"BIO 101\" --course-title \"Intro Biology\""),
            "{text}"
        );
        assert!(text.contains(">>> symcourse add --assignments labs bio-101"), "{text}");
        assert!(!text.contains("--preset"), "{text}");
    }

    #[test]
    fn line_course_can_choose_a_preset() {
        let tmp = tempfile::tempdir().unwrap();
        let text = lines(
            tmp.path(),
            None,
            "course\nnew course\nian-6xx\nIAN 6xx\nCourse title\ninformatics\nn\nn\nn\nquit\n",
        );
        assert!(tmp.path().join("ian-6xx/Containerfile").is_file(), "{text}");
        assert!(
            text.contains(
                ">>> symcourse new ian-6xx --preset informatics --course-number \"IAN 6xx\" --course-title \"Course title\""
            ),
            "{text}"
        );
        assert!(!text.contains(">>> symcourse add"), "{text}");
    }

    #[test]
    fn department_file_rejects_a_number_outside_its_prefixes() {
        let tmp = tempfile::tempdir().unwrap();
        let department = tmp.path().join("department.yml");
        fs::write(
            &department,
            "version: 1\nslug: msia\nname: MSIA\norg: informatics\ncourse_numbers:\n  - ian\n",
        )
        .unwrap();
        let text = lines(
            tmp.path(),
            Some(&department),
            "course\nnew course\nbio-101\nBIO 101\nIntro Biology\nplain\nquit\n",
        );
        assert!(text.contains("not a msia course number"), "{text}");
        assert!(!tmp.path().join("bio-101").exists());
        assert!(text.contains("Department file:"), "{text}");
        assert!(text.contains("Course numbers must match that file."), "{text}");
    }

    #[test]
    fn department_file_is_only_on_the_course_path() {
        let tmp = tempfile::tempdir().unwrap();
        let department = tmp.path().join("department.yml");
        fs::write(
            &department,
            "version: 1\nslug: msia\nname: MSIA\norg: informatics\ncourse_numbers:\n  - ian\n",
        )
        .unwrap();
        let skipped = lines(tmp.path(), Some(&department), "department\nquit\n");
        assert!(
            skipped.contains("choose course, training pack, or quit (got 'department')"),
            "{skipped}"
        );
        assert!(!skipped.contains("Department file:"), "{skipped}");
        let course = lines(tmp.path(), Some(&department), "course\nback\nquit\n");
        assert!(course.contains("Department file:"), "{course}");
        assert!(course.contains("Course numbers must match that file."), "{course}");
        assert!(!course.contains("Directory name"), "{course}");
        let pack = lines(tmp.path(), Some(&department), "pack\nskip-dept\nSkip Dept\nquit\n");
        assert!(!pack.contains("Department file:"), "{pack}");
        assert!(
            pack.contains(">>> symcourse train new skip-dept --title \"Skip Dept\""),
            "{pack}"
        );
    }

    #[test]
    fn existing_course_adds_a_lab_and_does_not_scaffold_again() {
        let tmp = tempfile::tempdir().unwrap();
        let course = tmp.path().join("bio-101");
        scaffold::scaffold(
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
        let text = lines(&course, None, "y\nn\nn\n");
        assert!(course.join("assignments/labs/lab.md").is_file(), "{text}");
        assert!(!text.contains("Directory name"), "{text}");
        assert!(text.contains(">>> symcourse add --assignments labs"), "{text}");
        assert!(!text.contains("symcourse new"), "{text}");
    }

    #[test]
    fn line_pack_writes_a_training_pack() {
        let tmp = tempfile::tempdir().unwrap();
        let text = lines(tmp.path(), None, "pack\nabstract-workshop\nAbstract workshop\nquit\n");
        assert!(tmp.path().join("abstract-workshop/training.yaml").is_file(), "{text}");
        assert!(
            text.contains(">>> symcourse train new abstract-workshop --title \"Abstract workshop\""),
            "{text}"
        );
        assert!(!text.contains("Add labs?"), "{text}");
    }
}
