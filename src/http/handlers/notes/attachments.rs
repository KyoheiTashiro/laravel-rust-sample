use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::models::{Attachment, Note, NotePolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewAttachment {
    #[validate(required, max_kilobytes(10240))]
    file: UploadedFile,
}

pub async fn store(
    user: Authenticated<User>,
    note: Note,
    Valid(form): Valid<NewAttachment>,
) -> laravel::Result<Redirect> {
    user.authorize(NotePolicy::manage, &note).await?;

    let name = form.file.client_name().to_owned();
    let size = form.file.size() as i64;
    let path = form.file.store(format!("notes/{}", note.id)).await?;

    create!(Attachment {
        note: &note,
        path,
        name,
        size
    })
    .await?;

    Ok(redirect!(super::show, &note))
}

pub async fn show(user: Authenticated<User>, note: Note, attachment: Attachment) -> laravel::Result<FileResponse> {
    user.authorize(NotePolicy::manage, &note).await?;

    Ok(storage::download(&attachment.path)?.name(&attachment.name))
}

pub async fn destroy(user: Authenticated<User>, note: Note, attachment: Attachment) -> laravel::Result<Redirect> {
    user.authorize(NotePolicy::manage, &note).await?;

    storage::delete(&attachment.path).await?;
    attachment.delete().await?;

    Ok(redirect!(super::show, &note))
}
