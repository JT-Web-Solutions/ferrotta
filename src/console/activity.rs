use laravel::console::{Console, command};

use crate::activity;

/// Delete the activity log's older entries.
#[command("activity:prune")]
async fn prune_activity(
    /// Keep what happened in this many days.
    #[arg(long, value_name = "DAYS", default_value_t = 365)]
    days: i64,
    console: &mut Console,
) -> laravel::Result<u8> {
    let deleted = activity::prune(days.max(1)).await?;

    console.success(format!("Activities deleted: {deleted}."));

    Ok(0)
}
