pub mod attachments;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use serde::Serialize;

use crate::events::NoteCreated;
use crate::models::{Attachment, Note, NotePolicy, User};

#[laravel::input(fills = Note)]
#[validate(authenticated)]
pub struct NoteInput {
    #[validate(required, max_length(255))]
    pub title: String,
    pub body: Option<String>,
}

#[laravel::query]
#[derive(Serialize)]
pub struct NoteFilters {
    #[validate(max_length(100))]
    search: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>, Query(filters): Query<NoteFilters>) -> laravel::Result<Page> {
    let notes = Note::query()
        .filter(Note::user_id.eq(user.id))
        .filter(
            filters
                .search
                .as_ref()
                .map(|term| Note::title.contains(term) | Note::body.contains(term)),
        )
        .order_by(Note::updated_at.desc())
        .order_by(Note::id.desc())
        .paginate(10)
        .await?
        .appends(&filters);

    Ok(inertia::render("Notes/Index", props! { notes, filters }))
}

pub async fn create() -> Page {
    inertia::render("Notes/Create", props! {})
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<NoteInput>) -> laravel::Result<Redirect> {
    let note = create!(Note { user: &*user, ..input }).await?;

    NoteCreated {
        note: note.clone(),
        user: User::clone(&user),
    }
    .dispatch()
    .await?;

    Ok(redirect!(show, &note))
}

pub async fn show(user: Authenticated<User>, note: Note) -> laravel::Result<Page> {
    user.authorize(NotePolicy::manage, &note).await?;

    let attachments = note.attachments().order_by(Attachment::id.asc()).get().await?;

    Ok(inertia::render("Notes/Show", props! { note, attachments }))
}

pub async fn edit(user: Authenticated<User>, note: Note) -> laravel::Result<Page> {
    user.authorize(NotePolicy::manage, &note).await?;

    Ok(inertia::render("Notes/Edit", props! { note }))
}

pub async fn update(
    user: Authenticated<User>,
    mut note: Note,
    Valid(input): Valid<NoteInput>,
) -> laravel::Result<Redirect> {
    user.authorize(NotePolicy::manage, &note).await?;

    update!(note { ..input }).await?;

    Ok(redirect!(show, &note))
}

pub async fn destroy(user: Authenticated<User>, note: Note) -> laravel::Result<Redirect> {
    user.authorize(NotePolicy::manage, &note).await?;

    for attachment in note.attachments().get().await? {
        storage::delete(&attachment.path).await?;
    }

    note.delete().await?;

    Ok(redirect!(index))
}
