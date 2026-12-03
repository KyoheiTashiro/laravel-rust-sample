use app::mail::NoteCreated;
use app::models::{Note, User};
use laravel::http::client::Attachment as Upload;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{mail, storage};

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/notes").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_create_a_note(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    app.post("/notes")
        .acting_as(&user)
        .form([("title", "買い物"), ("body", "牛乳")])
        .await
        .assert_redirect();

    app.assert_database_has("notes", json!({ "user_id": user.id, "title": "買い物" }))
        .await;
    mail.assert_queued_where::<NoteCreated>(|mail| mail.has_to(&user.email));

    Ok(())
}

#[laravel::test]
async fn a_note_needs_a_title(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/notes")
        .acting_as(&user)
        .form([("title", ""), ("body", "牛乳")])
        .await
        .assert_invalid(&["title"]);

    Ok(())
}

#[laravel::test]
async fn users_cannot_see_someone_elses_note(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let note = create!(Note {
        user: &owner,
        title: "秘密"
    })
    .await?;

    app.get(format!("/notes/{}", note.id))
        .acting_as(&stranger)
        .await
        .assert_status(403);

    Ok(())
}

#[laravel::test]
async fn users_can_attach_download_and_remove_a_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let note = create!(Note {
        user: &user,
        title: "領収書"
    })
    .await?;
    let attachments = format!("/notes/{}/attachments", note.id);

    app.post(&attachments)
        .acting_as(&user)
        .attach("file", Upload::from_data("合計 1,200 円", "receipt.txt"))
        .await
        .assert_redirect();

    let attachment = note.attachments().first_or_fail().await?;
    assert_eq!(attachment.name, "receipt.txt");
    disk.assert_exists(&attachment.path).await;

    app.get(format!("{attachments}/{}", attachment.id))
        .acting_as(&user)
        .await
        .assert_ok();

    app.delete(format!("{attachments}/{}", attachment.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    disk.assert_missing(&attachment.path).await;
    app.assert_database_count("attachments", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_list_shows_ten_notes_per_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for number in 1..=11 {
        create!(Note {
            user: &user,
            title: format!("メモ {number}")
        })
        .await?;
    }

    app.get("/notes")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Notes/Index")
        .has_count("notes.data", 10)
        .equals("notes.total", 11);

    app.get("/notes?page=2")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("notes.data", 1);

    Ok(())
}

#[laravel::test]
async fn the_list_can_be_searched_by_title_and_body(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    create!(Note {
        user: &user,
        title: "買い物",
        body: "牛乳"
    })
    .await?;
    create!(Note {
        user: &user,
        title: "牛乳の賞味期限"
    })
    .await?;
    create!(Note {
        user: &user,
        title: "読書"
    })
    .await?;
    create!(Note {
        user: &stranger,
        title: "牛乳"
    })
    .await?;

    app.get("/notes?search=%E7%89%9B%E4%B9%B3")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("notes.data", 2)
        .equals("filters.search", "牛乳");

    Ok(())
}

#[laravel::test]
async fn users_can_update_a_note(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let note = create!(Note {
        user: &user,
        title: "下書き"
    })
    .await?;

    app.put(format!("/notes/{}", note.id))
        .acting_as(&user)
        .form([("title", "清書"), ("body", "本文")])
        .await
        .assert_redirect();

    app.assert_database_has("notes", json!({ "id": note.id, "title": "清書", "body": "本文" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_update_someone_elses_note(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let note = create!(Note {
        user: &owner,
        title: "秘密"
    })
    .await?;

    app.put(format!("/notes/{}", note.id))
        .acting_as(&stranger)
        .form([("title", "改ざん")])
        .await
        .assert_forbidden();

    app.assert_database_has("notes", json!({ "id": note.id, "title": "秘密" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_note_removes_its_files(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let note = create!(Note {
        user: &user,
        title: "領収書"
    })
    .await?;

    app.post(format!("/notes/{}/attachments", note.id))
        .acting_as(&user)
        .attach("file", Upload::from_data("合計 1,200 円", "receipt.txt"))
        .await
        .assert_redirect();
    let attachment = note.attachments().first_or_fail().await?;

    app.delete(format!("/notes/{}", note.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    disk.assert_missing(&attachment.path).await;
    app.assert_database_count("notes", 0).await;
    app.assert_database_count("attachments", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_download_someone_elses_file(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let note = create!(Note {
        user: &owner,
        title: "領収書"
    })
    .await?;
    let attachments = format!("/notes/{}/attachments", note.id);

    app.post(&attachments)
        .acting_as(&owner)
        .attach("file", Upload::from_data("合計 1,200 円", "receipt.txt"))
        .await
        .assert_redirect();
    let attachment = note.attachments().first_or_fail().await?;

    app.get(format!("{attachments}/{}", attachment.id))
        .acting_as(&stranger)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_attachment_needs_a_file(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let note = create!(Note {
        user: &user,
        title: "領収書"
    })
    .await?;

    app.post(format!("/notes/{}/attachments", note.id))
        .acting_as(&user)
        .form([("file", "")])
        .await
        .assert_invalid(&["file"]);

    Ok(())
}

#[laravel::test]
async fn seeding_twice_keeps_one_demo_user_with_25_notes(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    app.seed(app::seeders::database).await;

    app.assert_database_count("users", 1).await;
    app.assert_database_has("notes", json!({ "title": "はじめてのメモ" }))
        .await;
    app.assert_database_count("notes", 25).await;

    Ok(())
}
