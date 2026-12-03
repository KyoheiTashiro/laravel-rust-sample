use laravel::mail;
use laravel::prelude::*;
use laravel::queue::Queueable;
use laravel::time::ToSpan;
use laravel::workflow::{Run, workflow};

use crate::http::handlers::notes;
use crate::mail::{GettingStartedTips, Welcome};
use crate::models::{Note, User};

#[derive(Queueable)]
pub struct OnboardUser {
    pub user_id: i64,
}

#[workflow(name = "users.onboard")]
impl OnboardUser {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("send welcome mail", self.send_welcome()).await?;

        run.sleep(3.days()).await?;

        if !run.step("check for notes", self.has_notes()).await? {
            run.step("send tips", self.send_tips()).await?;
        }

        Ok(())
    }
}

impl OnboardUser {
    async fn send_welcome(&self) -> laravel::Result<()> {
        let user = User::find_or_fail(self.user_id).await?;

        mail::to(&user)
            .send(Welcome {
                name: user.name.clone(),
                url: route!(notes::create)?,
            })
            .await?;

        Ok(())
    }

    async fn has_notes(&self) -> laravel::Result<bool> {
        Note::query().filter(Note::user_id.eq(self.user_id)).exists().await
    }

    async fn send_tips(&self) -> laravel::Result<()> {
        let user = User::find_or_fail(self.user_id).await?;

        mail::to(&user)
            .send(GettingStartedTips {
                name: user.name.clone(),
                url: route!(notes::create)?,
            })
            .await?;

        Ok(())
    }
}
