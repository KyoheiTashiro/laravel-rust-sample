mod notes;
mod users;

use laravel::db::seeder;

pub use notes::notes;
pub use users::{DEMO_EMAIL, users};

/// Creates the demo account with its sample notes. Safe to run repeatedly.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    notes().await?;

    Ok(())
}
