use laravel::http::client;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;

use crate::models::Webhook;
use crate::webhooks;

/// Tells one address that the site's content changed.
///
/// An address that doesn't answer with success fails the attempt, and one that's down for a
/// moment gets two more. A webhook that was deleted in the meantime is left alone.
#[derive(Queueable)]
pub struct NotifyWebhook {
    pub webhook_id: i64,
    pub event: String,
    /// The message as it is sent, which the signature is made from.
    pub body: String,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl NotifyWebhook {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut webhook) = Webhook::find(self.webhook_id).await? else {
            return Ok(());
        };

        let answer = client::post(&webhook.url)
            .header("x-ferrotta-event", &self.event)
            .header(
                "x-ferrotta-signature",
                webhooks::signature(&webhook.secret, &self.body)?,
            )
            .body(self.body, "application/json")
            .timeout(10.seconds())
            .await;

        let now: Timestamp = laravel::now().into();
        let status = answer.as_ref().ok().map(|answer| i32::from(answer.status().as_u16()));

        webhook.update().last_status(status).last_sent_at(Some(now)).await?;

        answer?.ensure_successful()?;

        Ok(())
    }
}
