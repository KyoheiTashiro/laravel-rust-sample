use laravel::mail::Mailable;
use laravel::prelude::*;

use crate::http::handlers::notes;
use crate::models::Note;

#[derive(Mailable)]
#[mail(subject = "メモを作成しました: {title}")]
pub struct NoteCreated {
    pub title: String,
    pub url: String,
}

impl NoteCreated {
    pub fn new(note: &Note) -> laravel::Result<Self> {
        Ok(Self {
            title: note.title.clone(),
            url: route!(notes::show, note)?,
        })
    }
}
