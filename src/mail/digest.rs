use laravel::mail::Mailable;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::http::handlers::notes;
use crate::models::Note;

#[derive(Mailable)]
#[mail(subject = "今週のメモ {count}件")]
pub struct WeeklyDigest {
    pub count: usize,
    pub notes: Vec<DigestNote>,
}

#[derive(Serialize, Deserialize)]
pub struct DigestNote {
    pub title: String,
    pub url: String,
}

impl WeeklyDigest {
    pub fn new(notes: &[Note]) -> laravel::Result<Self> {
        let notes = notes
            .iter()
            .map(|note| {
                Ok(DigestNote {
                    title: note.title.clone(),
                    url: route!(notes::show, note)?,
                })
            })
            .collect::<laravel::Result<Vec<_>>>()?;

        Ok(Self {
            count: notes.len(),
            notes,
        })
    }
}
