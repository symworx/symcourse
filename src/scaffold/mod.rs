// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Course scaffold. `new` writes a course tree. Department-file commands and the
//! migration-docs block live beside it. Training packs stay in `crate::train`.

mod assignments;
mod course;
mod department_file;
mod files;
mod migration;

pub use assignments::{
    AddAssignments,
    add_assignments,
};
pub use course::{
    NewCourse,
    scaffold,
};
pub use department_file::{
    create_department,
    delete_department,
    edit_department,
};
pub(crate) use files::{
    init_git_local,
    install_file,
    log,
    materialize,
};
pub(crate) use migration::upsert_marked_block;
