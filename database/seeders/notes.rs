use laravel::db::seeder;

use super::DEMO_EMAIL;
use crate::models::{Note, User};

/// Enough notes to paginate the list.
const DEMO_NOTES: usize = 25;

/// Gives the demo account its sample notes unless it already has some. Needs the `users` seeder to have run.
#[seeder]
pub async fn notes() -> laravel::Result<()> {
    let user = User::query().filter(User::email.eq(DEMO_EMAIL)).first_or_fail().await?;

    if Note::query().filter(Note::user_id.eq(user.id)).exists().await? {
        return Ok(());
    }

    Note::factory()
        .count(DEMO_NOTES)
        .for_(Note::user, &user)
        .create()
        .await?;

    Ok(())
}
