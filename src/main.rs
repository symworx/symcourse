// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

use std::{
    env,
    io::{
        self,
        Write,
    },
    path::PathBuf,
    process::ExitCode,
};

use clap::{
    Args,
    CommandFactory,
    Parser,
    Subcommand,
};
use symcourse::{
    assets::find_root,
    error::{
        Error,
        Result,
    },
    scaffold::{
        self,
        AddAssignments,
        NewCourse,
    },
    setup,
    train::{
        self,
        AddTask,
        NewPack,
    },
};

#[derive(Parser)]
#[command(
    name = "symcourse",
    about = "Scaffold a course repository or a training pack from catalog.yaml.",
    after_help = "\
Departments:
  ~/.local/symcourse/department.yml: slug, name, org, runtime, LMS, GitHub org, and course-number prefixes.

  departments         Menu for that file. Arrow keys choose new, edit, delete, or quit
  create department   Write department.yml. Shortcut for new
  edit department     Open department.yml. Shortcut for edit
  delete department   Remove department.yml. Shortcut for delete
",
    disable_help_subcommand = true
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Shapes, runtimes, orgs, and presets
    List,
    /// Show usage
    Help,
    /// Walk through a course, a training pack, or a department file
    Setup,
    /// Scaffold a course repository
    New(Box<NewArgs>),
    /// Add labs, checkpoints, or a project brief to a course
    Add(AddArgs),
    /// Scaffold a training pack, add a task, run checks, or export a learner copy
    Train(TrainArgs),
    /// Write a department file. Shortcut for the new choice in `departments`
    #[command(hide = true)]
    Create(CreateArgs),
    /// Menu for a department file. Arrow keys choose new, edit, or delete
    #[command(hide = true)]
    Departments,
    /// Open a department file. Shortcut for the edit choice in `departments`
    #[command(hide = true)]
    Edit(EditArgs),
    /// Remove a department file. Shortcut for the delete choice in `departments`
    #[command(hide = true)]
    Delete(DeleteArgs),
}

#[derive(Args)]
#[command(subcommand_required = true, arg_required_else_help = true)]
struct CreateArgs {
    #[command(subcommand)]
    command: CreateCommand,
}

#[derive(Subcommand)]
enum CreateCommand {
    /// Write department.yml from the stock template
    Department(DepartmentPathArgs),
}

#[derive(Args)]
#[command(subcommand_required = true, arg_required_else_help = true)]
struct EditArgs {
    #[command(subcommand)]
    command: EditCommand,
}

#[derive(Subcommand)]
enum EditCommand {
    /// Open department.yml in $VISUAL or $EDITOR
    Department(DepartmentPathArgs),
}

#[derive(Args)]
#[command(subcommand_required = true, arg_required_else_help = true)]
struct DeleteArgs {
    #[command(subcommand)]
    command: DeleteCommand,
}

#[derive(Subcommand)]
enum DeleteCommand {
    /// Remove department.yml
    Department(DepartmentPathArgs),
}

#[derive(Args)]
struct DepartmentPathArgs {
    /// File or directory (default: ~/.local/symcourse/department.yml)
    path: Option<PathBuf>,
}

#[derive(Args)]
struct AddArgs {
    /// Course directory (default: working directory)
    dir: Option<PathBuf>,
    /// Comma-separated: labs, checkpoints, projects
    #[arg(long)]
    assignments: String,
    /// Substituted as __LMS__ (default: the course LMS)
    #[arg(long)]
    lms: Option<String>,
}

#[derive(Args)]
#[command(subcommand_required = true, arg_required_else_help = true)]
struct TrainArgs {
    #[command(subcommand)]
    command: TrainCommand,
}

#[derive(Subcommand)]
enum TrainCommand {
    /// Scaffold a training pack (brief, workspace, and check)
    New(TrainNewArgs),
    /// Add a rubric task under trainings/<slug>/
    Add(TrainAddArgs),
    /// Add the next module-NN. The learner creates the working file
    AddModule(TrainAddModuleArgs),
    /// List rubric tasks and run command checks
    Check(TrainCheckArgs),
    /// Copy a pack for a learner. solutions/ is omitted unless --with-solutions
    Export(TrainExportArgs),
}

#[derive(Args)]
struct TrainNewArgs {
    /// Pack / directory name, e.g. abstract-workshop
    name: String,
    /// Destination (default: ./<name> under the working directory)
    outdir: Option<PathBuf>,
    /// Human title
    #[arg(long)]
    title: String,
    /// Pack runtime (default: none)
    #[arg(long)]
    runtime: Option<String>,
    /// Named combo. writing = training + none. Course presets are rejected
    #[arg(long)]
    preset: Option<String>,
    /// GitHub org for clone URLs
    #[arg(long = "github-org")]
    github_org: Option<String>,
}

#[derive(Args)]
struct TrainAddArgs {
    /// Task slug, e.g. revise-abstract
    slug: String,
    /// Pack or course directory (default: working directory)
    dir: Option<PathBuf>,
    /// Task title (default: the slug)
    #[arg(long)]
    title: Option<String>,
    /// Check kind. This slice writes rubric checks
    #[arg(long, default_value = "rubric")]
    check: String,
    /// Runtime recorded on this task. Must be one the training shape allows
    #[arg(long)]
    runtime: Option<String>,
    /// Also write solutions/response.md beside the workspace
    #[arg(long)]
    solutions: bool,
}

#[derive(Args)]
struct TrainAddModuleArgs {
    /// Pack or course directory (default: working directory)
    dir: Option<PathBuf>,
    /// Module title
    #[arg(long)]
    title: String,
    /// Working file the learner creates, relative to workspace/
    #[arg(long, default_value = "response.md")]
    file: String,
    /// Also write an empty solutions/<file>
    #[arg(long)]
    solutions: bool,
}

#[derive(Args)]
struct TrainCheckArgs {
    /// One task slug (default: every task in training.yaml)
    slug: Option<String>,
    /// Pack directory (default: working directory)
    #[arg(long)]
    dir: Option<PathBuf>,
    /// Overlay solutions/ onto a copy of the workspace and run command checks there
    #[arg(long)]
    solutions: bool,
}

#[derive(Args)]
struct TrainExportArgs {
    /// Destination directory. Must not already exist
    dest: PathBuf,
    /// Pack directory (default: working directory)
    #[arg(long)]
    pack: Option<PathBuf>,
    /// Omit solutions/ unless --with-solutions
    #[arg(long, required = true)]
    learner: bool,
    /// Keep solutions/ in the learner copy
    #[arg(long)]
    with_solutions: bool,
}

#[derive(Args)]
struct NewArgs {
    /// Repo / directory name, e.g. bio-101
    course_name: String,
    /// Destination (default: ./<course-name> under the working directory)
    outdir: Option<PathBuf>,
    /// Catalog / display code (alias: --code)
    #[arg(long = "course-number", visible_alias = "code")]
    course_number: Option<String>,
    /// Human title (alias: --title)
    #[arg(long = "course-title", visible_alias = "title")]
    course_title: Option<String>,
    /// Folder spine (default from catalog)
    #[arg(long)]
    shape: Option<String>,
    /// Language runtime stubs: none or uv
    #[arg(long)]
    runtime: Option<String>,
    /// Identity overlay (default from catalog)
    #[arg(long)]
    org: Option<String>,
    /// Named combo; informatics = course + uv + informatics. Other flags override
    #[arg(long)]
    preset: Option<String>,
    /// Substituted as __LMS__
    #[arg(long)]
    lms: Option<String>,
    /// GitHub org for clone URLs
    #[arg(long = "github-org")]
    github_org: Option<String>,
    /// HTML study hub and Pages workflow
    #[arg(long = "with-pages")]
    with_pages: bool,
    /// Skip nested `symkit install`
    #[arg(long = "no-agents")]
    no_agents: bool,
    /// Passed to nested symkit (grok, claude, codex, all, none)
    #[arg(long)]
    adapters: Option<String>,
    /// Do not create migration-docs/ and do not refresh its .gitkeep exceptions
    #[arg(long = "no-migration-docs")]
    no_migration_docs: bool,
    /// Department file. Checks course numbers. Fills empty org, runtime, LMS, and GitHub org
    #[arg(long)]
    department: Option<PathBuf>,
}

fn main() -> ExitCode {
    // `println!` panics on EPIPE. A closed pipe means the reader finished.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if pipe_closed_message(&info.to_string()) {
            std::process::exit(0);
        }
        default_hook(info);
    }));
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if is_broken_pipe(&err) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}

/// Rust reports `EPIPE` as an error instead of the default signal.
fn is_broken_pipe(err: &Error) -> bool {
    matches!(err, Error::Io(source) if source.kind() == io::ErrorKind::BrokenPipe)
}

fn pipe_closed_message(text: &str) -> bool {
    let printing = text.contains("failed printing to stdout") || text.contains("failed printing to stderr");
    printing && text.contains("Broken pipe")
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        None | Some(Command::Help) => {
            Cli::command().print_long_help()?;
            writeln!(io::stdout())?;
            Ok(())
        }
        Some(Command::List) => {
            let root = find_root()?;
            let catalog = symcourse::catalog::Catalog::load(&root.join("catalog.yaml"))?;
            let mut out = io::stdout().lock();
            write!(out, "{}", catalog.format_list())?;
            writeln!(out, "Departments: symcourse departments")?;
            writeln!(out)?;
            Ok(())
        }
        Some(Command::Setup) => {
            let root = find_root()?;
            let cwd = env::current_dir()?;
            setup::run(&root, &cwd)
        }
        Some(Command::New(args)) => {
            let root = find_root()?;
            let outdir = match args.outdir {
                Some(path) => path,
                None => env::current_dir()?.join(&args.course_name),
            };
            scaffold::scaffold(
                &root,
                &NewCourse {
                    course_name: args.course_name,
                    outdir,
                    course_number: args.course_number.unwrap_or_default(),
                    course_title: args.course_title.unwrap_or_default(),
                    shape: args.shape,
                    runtime: args.runtime,
                    org: args.org,
                    preset: args.preset,
                    lms: args.lms,
                    github_org: args.github_org,
                    with_pages: args.with_pages,
                    with_agents: !args.no_agents,
                    adapters: args.adapters,
                    migration_docs: !args.no_migration_docs,
                    department: args.department,
                },
            )
        }
        Some(Command::Add(args)) => {
            let root = find_root()?;
            let dir = match args.dir {
                Some(path) => path,
                None => env::current_dir()?,
            };
            scaffold::add_assignments(
                &root,
                &AddAssignments {
                    dir,
                    assignments: args.assignments,
                    lms: args.lms,
                },
            )
        }
        Some(Command::Train(args)) => train(args),
        Some(Command::Create(args)) => {
            let CreateCommand::Department(department) = args.command;
            let root = find_root()?;
            let dest = department_dest(department.path)?;
            scaffold::create_department(&root, &dest)?;
            Ok(())
        }
        Some(Command::Edit(args)) => {
            let EditCommand::Department(department) = args.command;
            let root = find_root()?;
            let dest = department_dest(department.path)?;
            scaffold::edit_department(&root, &dest)
        }
        Some(Command::Delete(args)) => {
            let DeleteCommand::Department(department) = args.command;
            let root = find_root()?;
            let dest = department_dest(department.path)?;
            scaffold::delete_department(&root, &dest)
        }
        Some(Command::Departments) => {
            let root = find_root()?;
            let dest = department_dest(None)?;
            symcourse::departments::run(&root, &dest)
        }
    }
}

fn train(args: TrainArgs) -> Result<()> {
    let root = find_root()?;
    match args.command {
        TrainCommand::New(args) => {
            let outdir = match args.outdir {
                Some(path) => path,
                None => env::current_dir()?.join(&args.name),
            };
            train::new_pack(
                &root,
                &NewPack {
                    name: args.name,
                    outdir,
                    title: args.title,
                    runtime: args.runtime,
                    preset: args.preset,
                    github_org: args.github_org,
                },
            )
        }
        TrainCommand::Add(args) => {
            let dir = match args.dir {
                Some(path) => path,
                None => env::current_dir()?,
            };
            train::add_task(
                &root,
                &AddTask {
                    slug: args.slug,
                    dir,
                    title: args.title,
                    check: args.check,
                    runtime: args.runtime,
                    solutions: args.solutions,
                },
            )
        }
        TrainCommand::AddModule(args) => {
            let dir = match args.dir {
                Some(path) => path,
                None => env::current_dir()?,
            };
            train::add_module(
                &root,
                &train::AddModule {
                    dir,
                    title: args.title,
                    file: args.file,
                    solutions: args.solutions,
                },
            )
        }
        TrainCommand::Check(args) => {
            let dir = match args.dir {
                Some(path) => path,
                None => env::current_dir()?,
            };
            let report = train::check(&dir, args.slug.as_deref(), args.solutions)?;
            let mut out = io::stdout().lock();
            for line in &report.lines {
                writeln!(out, "{line}")?;
            }
            if report.failures.is_empty() {
                Ok(())
            } else {
                Err(Error::Msg(report.failures.join("; ")))
            }
        }
        TrainCommand::Export(args) => {
            if !args.learner {
                return Err(Error::Msg("pass --learner to omit solutions/".into()));
            }
            let pack = match args.pack {
                Some(path) => path,
                None => env::current_dir()?,
            };
            train::export_learner(&pack, &args.dest, args.with_solutions)
        }
    }
}

fn department_dest(path: Option<PathBuf>) -> Result<PathBuf> {
    match path {
        Some(path) => Ok(path),
        None => symcourse::departments::default_department_file(),
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::{
        Cli,
        Error,
    };

    #[test]
    fn help_puts_department_commands_in_their_own_section() {
        let mut cmd = Cli::command().term_width(120);
        let mut buf = Vec::new();
        cmd.write_long_help(&mut buf).unwrap();
        let text = String::from_utf8(buf).unwrap();
        let (commands, departments) = text.split_once("Departments:").expect("departments heading");
        assert!(commands.contains("Commands:"), "{text}");
        assert!(commands.contains("\n  new "), "{commands}");
        assert!(commands.contains("\n  train "), "{commands}");
        assert!(!commands.contains("\n  departments"), "{commands}");
        assert!(!commands.contains("\n  create"), "{commands}");
        assert!(!commands.contains("\n  edit"), "{commands}");
        assert!(!commands.contains("\n  delete"), "{commands}");
        assert!(
            departments.contains("~/.local/symcourse/department.yml:"),
            "{departments}"
        );
        assert!(
            departments.contains("\n  departments         Menu for that file."),
            "{departments}"
        );
        assert!(
            departments.contains("\n  create department   Write department.yml."),
            "{departments}"
        );
        assert!(
            departments.contains("\n  edit department     Open department.yml."),
            "{departments}"
        );
        assert!(
            departments.contains("\n  delete department   Remove department.yml."),
            "{departments}"
        );
    }

    #[test]
    fn closed_pipe_is_a_quiet_success() {
        let broken = Error::Io(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
        assert!(super::is_broken_pipe(&broken));
        let missing = Error::Io(std::io::Error::from(std::io::ErrorKind::NotFound));
        assert!(!super::is_broken_pipe(&missing));
        assert!(!super::is_broken_pipe(&Error::Msg("Broken pipe".into())));
        assert!(super::pipe_closed_message(
            "failed printing to stdout: Broken pipe (os error 32)"
        ));
        assert!(!super::pipe_closed_message("catalog not found: Broken pipe"));
    }
}
