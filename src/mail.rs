use laravel::mail::Mailable;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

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

#[derive(Mailable)]
#[mail(subject = "{name}さん、ようこそ")]
pub struct Welcome {
    pub name: String,
    pub url: String,
}

#[derive(Mailable)]
#[mail(subject = "最初のメモを書いてみませんか")]
pub struct GettingStartedTips {
    pub name: String,
    pub url: String,
}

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
