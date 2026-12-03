use laravel::console::{Console, command};
use laravel::mail;
use laravel::time::{Dates, ToSpan};

use crate::mail::WeeklyDigest;
use crate::models::Note;

/// Email each user a digest of the notes they created in the last 7 days.
#[command("digest:send")]
pub async fn send_digest(console: &mut Console) -> laravel::Result<()> {
    let notes = Note::query()
        .with(Note::user)
        .filter(Note::created_at.ge(laravel::now().timestamp().minus(7.days())))
        .order_by(Note::user_id.asc())
        .order_by(Note::id.asc())
        .get()
        .await?;

    let mut sent = 0;
    for notes in notes.chunk_by(|a, b| a.user_id == b.user_id) {
        mail::to(&notes[0].user).queue(WeeklyDigest::new(notes)?).await?;
        sent += 1;
    }

    console.info(format!("Queued {sent} weekly digest(s)."));

    Ok(())
}
