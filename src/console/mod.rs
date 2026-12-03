mod digest;
mod inspire;

use laravel::schedule::{self, Schedule, Weekday};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    // The scheduler runs in UTC: Sunday 23:00 UTC is Monday 08:00 in Japan.
    schedule.command("digest:send").weekly_on(Weekday::Sunday, "23:00");
}
