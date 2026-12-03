use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Smtp {
    #[env("MAIL_HOST", default = "127.0.0.1")]
    pub host: String,
    #[env("MAIL_PORT", default = 1025)]
    pub port: u16,
}
