use app::events::NoteCreated;
use app::listeners::send_note_created_mail;
use app::mail::NoteCreated as NoteCreatedMail;
use app::models::{Note, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_new_note_is_announced_to_its_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let note = create!(Note::factory() {
        user: &user,
        title: "買い物"
    })
    .await?;
    let mail = mail::fake();

    app.listener(
        send_note_created_mail,
        NoteCreated {
            note,
            user: user.clone(),
        },
    )
    .await?;

    mail.assert_queued_where::<NoteCreatedMail>(|queued| {
        queued.has_to(&user.email) && queued.mailable().title == "買い物"
    });

    Ok(())
}
