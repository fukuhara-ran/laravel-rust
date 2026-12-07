use laravel::testing::prelude::*;
use serde_json::json;

use app::models::{Role, User, UserPolicy};

#[laravel::test]
async fn guests_cannot_manage_users(app: Application) -> laravel::Result<()> {
    app.get("/users").await.assert_redirect();

    let user = User::factory().create().await?;

    app.post("/users")
        .acting_as(&user)
        .form([
            ("name", "Jane"),
            ("email", "jane@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn plain_users_cannot_manage_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/users").acting_as(&user).await.assert_forbidden();

    app.get("/users/create").acting_as(&user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_see_only_plain_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let plain = User::factory().create().await?;
    let other_admin = User::factory().admin().create().await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Index")
        .has_count("users.data", 1)
        .first("users.data", |row| row.equals("id", plain.id).etc());

    let _ = other_admin;

    Ok(())
}

#[laravel::test]
async fn superadmins_see_all_users(app: Application) -> laravel::Result<()> {
    let superadmin = User::factory().superadmin().create().await?;
    let _admin = User::factory().admin().create().await?;
    let _plain = User::factory().create().await?;

    app.get("/users")
        .acting_as(&superadmin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("users.data", 3);

    Ok(())
}

#[laravel::test]
async fn admins_can_create_plain_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/users")
        .acting_as(&admin)
        .form([
            ("name", "Jane Doe"),
            ("email", "jane@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "email": "jane@example.com", "role": "user" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn admins_cannot_assign_the_superadmin_role(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/users")
        .acting_as(&admin)
        .form([
            ("name", "Jane Doe"),
            ("email", "jane@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
            ("role", "superadmin"),
        ])
        .await
        .assert_invalid(&["role"]);

    app.assert_database_missing("users", json!({ "email": "jane@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn superadmins_can_create_admins(app: Application) -> laravel::Result<()> {
    let superadmin = User::factory().superadmin().create().await?;

    app.post("/users")
        .acting_as(&superadmin)
        .form([
            ("name", "Jane Doe"),
            ("email", "jane@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
            ("role", "admin"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "email": "jane@example.com", "role": "admin" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn superadmins_can_change_roles(app: Application) -> laravel::Result<()> {
    let superadmin = User::factory().superadmin().create().await?;
    let plain = User::factory().create().await?;

    app.put(format!("/users/{}", plain.id))
        .acting_as(&superadmin)
        .form([
            ("name", plain.name.clone()),
            ("email", plain.email.clone()),
            ("role", "admin".to_string()),
        ])
        .await
        .assert_redirect();

    let plain = User::find_or_fail(plain.id).await?;

    assert_eq!(plain.role, Role::Admin);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_edit_admins(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other_admin = User::factory().admin().create().await?;

    app.put(format!("/users/{}", other_admin.id))
        .acting_as(&admin)
        .form([("name", other_admin.name.clone()), ("email", other_admin.email.clone())])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn mass_assigned_roles_are_ignored_for_superadmins(app: Application) -> laravel::Result<()> {
    let superadmin = User::factory().superadmin().create().await?;

    app.post("/users")
        .acting_as(&superadmin)
        .form([
            ("name", "Jane Doe"),
            ("email", "jane@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
            ("role", "superadmin"),
        ])
        .await;

    app.assert_database_missing("users", json!({ "email": "jane@example.com", "role": "superadmin" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_their_own_account(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.delete(format!("/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.assert_model_exists(&admin).await;

    let _ = UserPolicy::delete(&admin, &admin);

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_plain_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let plain = User::factory().create().await?;

    app.delete(format!("/users/{}", plain.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_model_missing(&plain).await;

    Ok(())
}

#[laravel::test]
async fn the_user_props_do_not_expose_passwords(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let plain = User::factory().create().await?;

    app.get(format!("/users/{}/edit", plain.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Edit")
        .has("target")
        .missing("target.password")
        .missing("target.password_hash");

    Ok(())
}
