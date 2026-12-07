use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn the_dashboard_shows_the_logged_in_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("user.name", user.name.clone())
        .equals("user.email", user.email.clone())
        .missing("user.password");

    Ok(())
}
