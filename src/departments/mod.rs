// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Department file and the `symcourse departments` menu.
//! Create, edit, and delete stay in `scaffold::department_file`.

mod file;
mod menu;

pub use file::{
    DepartmentFile,
    load,
    overlay,
    parse,
};
pub use menu::{
    default_department_file,
    resolve_department_file,
    run,
};
