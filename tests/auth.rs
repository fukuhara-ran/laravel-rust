use laravel::testing::prelude::*;

use app::models::User;

#[laravel::test]
async fn guests_are_redirected_from_the_dashboard(app: Application) -> laravel::Result<()> {
    app.get("/dashboard").await.assert_redirect();

    Ok(())
}

#[laravel::test]
async fn guests_see_the_login_page(app: Application) -> laravel::Result<()> {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");

    Ok(())
}

#[laravel::test]
async fn authenticated_users_cannot_see_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect().assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn logins_with_a_wrong_password_fail(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await;

    response.assert_guest();

    Ok(())
}

#[laravel::test]
async fn logins_are_throttled_after_five_attempts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let form = [("email", user.email.as_str()), ("password", "wrong-password")];

    for _ in 0..5 {
        app.post("/login").form(form).await.assert_guest();
    }

    app.post("/login").form(form).await.assert_status(429).assert_guest();

    app.travel(1.minutes());

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.post("/logout").acting_as(&user).await;

    response.assert_redirect().assert_guest();

    Ok(())
}
