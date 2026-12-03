mod app;
pub mod assets;
pub mod config;
mod console;
pub mod content;
pub mod docs;
pub mod events;
pub mod globals;
pub mod http;
pub mod images;
pub mod jobs;
pub mod listeners;
pub mod lists;
pub mod locale;
pub mod mail;
pub mod models;
pub mod navigation;
pub mod pages;
pub mod roles;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod settings;
pub mod site;
pub mod svg;
pub mod testing;
pub mod websites;

pub use app::{configure, create};
