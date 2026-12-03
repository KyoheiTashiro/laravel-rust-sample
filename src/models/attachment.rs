use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Note;

#[model]
pub struct Attachment {
    pub id: i64,
    pub note_id: i64,
    #[serde(skip)]
    pub path: String,
    pub name: String,
    pub size: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub note: BelongsTo<Note>,
}
