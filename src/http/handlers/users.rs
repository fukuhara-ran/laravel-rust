use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Role, User, UserPolicy};

#[laravel::input(fills = User)]
#[validate(authorize(UserPolicy::create_user))]
pub struct StoreUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
    #[fill(skip)]
    #[serde(default)]
    #[validate(one_of("admin", "user"))]
    pub role: Option<String>,
}

#[laravel::input(fills = User)]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email, ignore = route("user")))]
    pub email: String,
    #[fill(skip)]
    #[serde(default)]
    #[validate(one_of("admin", "user"))]
    pub role: Option<String>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::view_any, ()).await?;

    let query = if user.role == Role::Admin {
        User::query().filter(User::role.eq(Role::User))
    } else {
        User::query()
    };

    let users = query.order_by(User::name).paginate(15).await?.with_query_string();

    Ok(inertia::render("Users/Index", props! { users }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::create_user, ()).await?;

    let can = json!({
        "admin": user.can(UserPolicy::create_admin, ()).await?,
    });

    Ok(inertia::render("Users/Create", props! { "can" => can }))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<StoreUser>) -> laravel::Result<Redirect> {
    let role = match input.role.as_deref() {
        Some("admin") => Role::Admin,
        _ => Role::User,
    };

    if role == Role::Admin {
        user.authorize(UserPolicy::create_admin, ()).await?;
    }

    create!(User { role, ..input }).await?;

    inertia::flash("toast", "Akun berhasil dibuat.")?;

    Ok(redirect!(index))
}

pub async fn edit(user: Authenticated<User>, target: User) -> laravel::Result<Page> {
    user.authorize(UserPolicy::update, &target).await?;

    let can = json!({
        "admin": user.role.can_manage(Role::Admin),
        "is_superadmin": user.role == Role::Superadmin,
    });

    Ok(inertia::render("Users/Edit", props! { target, "can" => can }))
}

pub async fn update(
    user: Authenticated<User>,
    mut target: User,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    let new_role = match input.role.as_deref() {
        Some("admin") => Role::Admin,
        _ => Role::User,
    };

    if target.role == Role::Superadmin && new_role != target.role {
        laravel::abort!(403, "Superadmin tidak dapat diturunkan rolenya.");
    }

    if new_role == Role::Admin {
        user.authorize(UserPolicy::create_admin, ()).await?;
    }

    update!(target {
        role: new_role,
        ..input
    })
    .await?;

    inertia::flash("toast", "Akun berhasil diperbarui.")?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::delete, &target).await?;

    target.delete().await?;

    inertia::flash("toast", "Akun berhasil dihapus.")?;

    Ok(redirect!(index))
}
