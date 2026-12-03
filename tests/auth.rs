use app::models::User;
use app::workflows::OnboardUser;
use laravel::testing::prelude::*;
use laravel::workflow;

#[laravel::test]
async fn visitors_can_register(app: Application) -> laravel::Result<()> {
    let workflows = workflow::fake();

    app.post("/register")
        .form([
            ("name", "山田 太郎"),
            ("email", "Taro@Example.com"),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_redirect_to("/notes")
        .assert_authenticated();

    let user = User::query()
        .filter(User::email.eq("taro@example.com"))
        .first_or_fail()
        .await?;
    workflows.assert_started_where::<OnboardUser>(|run| run.user_id == user.id);

    Ok(())
}

#[laravel::test]
async fn an_email_can_only_register_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let workflows = workflow::fake();

    app.post("/register")
        .form([
            ("name", "山田 太郎"),
            ("email", user.email.as_str()),
            ("password", "correct-horse"),
            ("password_confirmation", "correct-horse"),
        ])
        .await
        .assert_invalid(&["email"]);

    workflows.assert_nothing_started();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/notes")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}
