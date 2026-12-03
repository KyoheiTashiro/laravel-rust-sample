use app::mail::WeeklyDigest;
use app::models::{Note, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};

#[laravel::test]
async fn the_digest_lists_only_notes_from_the_last_week(app: Application) -> laravel::Result<()> {
    let active = User::factory().create().await?;
    let idle = User::factory().create().await?;
    let long_ago = laravel::now().timestamp().minus(8.days());
    create!(Note {
        user: &active,
        title: "今週"
    })
    .await?;
    create!(Note {
        user: &active,
        title: "先々週",
        created_at: long_ago
    })
    .await?;
    create!(Note {
        user: &idle,
        title: "昔",
        created_at: long_ago
    })
    .await?;
    let mail = mail::fake();

    app.command("digest:send").await.assert_successful();

    mail.assert_queued_times::<WeeklyDigest>(1);
    mail.assert_queued_where::<WeeklyDigest>(|queued| {
        let digest = queued.mailable();
        queued.has_to(&active.email) && digest.count == 1 && digest.notes[0].title == "今週"
    });

    Ok(())
}
