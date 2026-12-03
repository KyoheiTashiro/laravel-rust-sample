use laravel::event::{Event, listener};
use laravel::mail;

use crate::events::NoteCreated;
use crate::mail::NoteCreated as NoteCreatedMail;

#[listener]
pub async fn send_note_created_mail(event: Event<NoteCreated>) -> laravel::Result<()> {
    mail::to(&event.user).queue(NoteCreatedMail::new(&event.note)?).await?;

    Ok(())
}
