use laravel::db::seeder;
use laravel::model::create;

use crate::config::services::Superadmin;
use crate::models::{Role, User};

#[seeder]
pub async fn superadmin() -> laravel::Result<()> {
    let config = laravel::config();
    let section = config.section::<Superadmin>();

    User::first_or_create(
        User::email.eq(section.email.clone()),
        create!(User::factory() {
            name: &section.name,
            email: &section.email,
            password: &section.password,
            role: Role::Superadmin,
        }),
    )
    .await?;

    Ok(())
}
