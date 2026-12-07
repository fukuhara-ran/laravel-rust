use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[default]
    pub role: Role,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Superadmin,
    Admin,
    User,
}

impl Role {
    pub fn can_manage(self, other: Role) -> bool {
        matches!((self, other), (Role::Superadmin, _) | (Role::Admin, Role::User))
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.role.can_manage(Role::User)
    }

    pub fn create_user(user: &User) -> bool {
        user.role.can_manage(Role::User)
    }

    pub fn create_admin(user: &User) -> bool {
        user.role.can_manage(Role::Admin)
    }

    pub fn update(user: &User, target: &User) -> bool {
        user.id != target.id && user.role.can_manage(target.role)
    }

    pub fn delete(user: &User, target: &User) -> bool {
        user.id != target.id && user.role.can_manage(target.role)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(Role::Admin))
    }

    pub fn superadmin(self) -> Self {
        self.state(|user, _| user.role(Role::Superadmin))
    }
}
