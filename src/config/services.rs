use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Superadmin {
    #[env("SUPERADMIN_NAME", required)]
    pub name: String,
    #[env("SUPERADMIN_EMAIL", required)]
    pub email: String,
    #[env("SUPERADMIN_PASSWORD", required)]
    pub password: String,
}
