// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

use std::path::PathBuf;

use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("catalog not found: {0}")]
    CatalogMissing(PathBuf),
    #[error("templates not found: {0}")]
    TemplatesMissing(PathBuf),
    #[error(
        "cannot find catalog.yaml and templates/ (set SYMCOURSE_ROOT, or run from a checkout; cargo-install uses an embedded copy)"
    )]
    RootNotFound,
    #[error("unknown --{kind} '{ident}' (known: {known})")]
    UnknownId {
        kind: &'static str,
        ident: String,
        known: String,
    },
    #[error("invalid course-name: {0}")]
    InvalidCourseName(String),
    #[error("invalid name: {0}")]
    InvalidName(String),
    #[error("--course-number (or --code) is required")]
    MissingCourseNumber,
    #[error("--course-title (or --title) is required")]
    MissingCourseTitle,
    #[error("--title is required")]
    MissingPackTitle,
    #[error("shape '{shape}' is created with `{cli}`")]
    ShapeCommand { shape: String, cli: String },
    #[error("preset '{preset}' uses shape '{shape}', created with `{cli}`")]
    PresetShape { preset: String, shape: String, cli: String },
    #[error("preset '{preset}' sets org '{org}'; a training pack stays org none")]
    TrainPresetOrg { preset: String, org: String },
    #[error("runtime '{runtime}' is not used by shape '{shape}' (allowed: {allowed})")]
    RuntimeNotAllowed {
        runtime: String,
        shape: String,
        allowed: String,
    },
    #[error("refusing to write inside the symcourse checkout: {0}")]
    KitRoot(PathBuf),
    #[error("missing template: {0}")]
    MissingTemplate(String),
    #[error("department file not found: {0}")]
    DepartmentMissing(PathBuf),
    #[error("{path}: {message}")]
    DepartmentInvalid { path: PathBuf, message: String },
    #[error("course '{name}' ({number}) is not a {slug} course number ({allowed})")]
    CourseNumberRejected {
        name: String,
        number: String,
        slug: String,
        allowed: String,
    },
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("catalog.yaml: {0}")]
    Yaml(#[from] serde_yaml::Error),
    #[error("{0}")]
    Msg(String),
}
