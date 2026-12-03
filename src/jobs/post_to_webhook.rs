use laravel::http::client;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::Value;

/// Posts what a visitor sent through a form to the address the form names.
///
/// An address that doesn't answer with success fails the attempt, and a service that's down for a
/// moment gets two more.
#[derive(Queueable)]
pub struct PostToWebhook {
    pub url: String,
    pub submission: Value,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl PostToWebhook {
    pub async fn handle(self) -> laravel::Result<()> {
        client::post(&self.url)
            .json(&self.submission)
            .timeout(10.seconds())
            .ensure_successful()
            .await?;

        Ok(())
    }
}
