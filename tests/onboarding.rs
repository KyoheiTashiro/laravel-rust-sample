use app::mail::{GettingStartedTips, Welcome};
use app::models::{Note, User};
use app::workflows::OnboardUser;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn users_without_notes_get_tips_after_three_days(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    let run = app.workflow(OnboardUser { user_id: user.id }).await;

    mail.assert_sent_where::<Welcome>(|sent| sent.has_to(&user.email));
    mail.assert_not_sent::<GettingStartedTips>();
    run.assert_sleeping();

    app.travel(3.days());
    run.advance().await;

    mail.assert_sent_where::<GettingStartedTips>(|sent| sent.has_to(&user.email));
    run.assert_completed();

    Ok(())
}

#[laravel::test]
async fn users_with_a_note_get_no_tips(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    let run = app.workflow(OnboardUser { user_id: user.id }).await;
    create!(Note {
        user: &user,
        title: "買い物"
    })
    .await?;

    app.travel(3.days());
    run.advance().await;

    mail.assert_not_sent::<GettingStartedTips>();
    run.assert_step_not_ran("send tips");
    run.assert_completed();

    Ok(())
}
