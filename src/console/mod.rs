mod activity;
mod assets;
mod backups;
mod content;
mod forms;
mod inspire;
mod install;
mod mail;
mod pages;
mod search;
mod users;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("forms:prune-uploads").daily();
    schedule.command("activity:prune").daily();
}
