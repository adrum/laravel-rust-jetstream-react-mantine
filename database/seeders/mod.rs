use laravel::db::seeder;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    let factory = User::factory();
    // @chisel-teams
    let factory = factory.with_personal_team();
    // @end-chisel-teams

    factory.create().name("Test User").email("test@example.com").await?;

    Ok(())
}
