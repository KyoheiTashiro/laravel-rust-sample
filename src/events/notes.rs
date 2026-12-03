use laravel::event::Event;

use crate::models::{Note, User};

#[derive(Event)]
pub struct NoteCreated {
    pub note: Note,
    pub user: User,
}
