use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

pub const DEMO_EMAIL: &str = "test@example.com";

/// Creates the demo account (password: `password`) unless it already exists.
#[seeder]
pub async fn users() -> laravel::Result<()> {
    if User::query().filter(User::email.eq(DEMO_EMAIL)).exists().await? {
        return Ok(());
    }

    create!(User::factory() {
        name: "Test User",
        email: DEMO_EMAIL,
    })
    .await?;

    Ok(())
}
