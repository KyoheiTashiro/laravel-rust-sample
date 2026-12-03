use laravel::db::seeder;
use laravel::model::create;

use super::DEMO_EMAIL;
use crate::models::{Note, User};

/// Enough notes to fill three pages of the list.
const DEMO_NOTES: u64 = 25;

/// Tops the demo account's notes up to `DEMO_NOTES`. Needs the `users` seeder to have run.
#[seeder]
pub async fn notes() -> laravel::Result<()> {
    let user = User::query().filter(User::email.eq(DEMO_EMAIL)).first_or_fail().await?;

    let existing = Note::query().filter(Note::user_id.eq(user.id)).count().await?;

    if existing == 0 {
        create!(Note {
            user: &user,
            title: "はじめてのメモ",
            body: "ファイルを添付してみましょう。",
        })
        .await?;
    }

    for number in existing.max(1) + 1..=DEMO_NOTES {
        create!(Note {
            user: &user,
            title: format!("サンプルメモ {number}"),
            body: format!("{number} 件目のサンプルです。一覧のページ送りと検索を試せます。"),
        })
        .await?;
    }

    Ok(())
}
