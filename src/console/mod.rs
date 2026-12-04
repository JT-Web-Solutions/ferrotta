mod assets;
mod forms;
mod inspire;
mod mail;
mod pages;
mod search;
mod users;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("forms:prune-uploads").daily();
}
