use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    committing().refresh_database()
}

/// An application whose tests write to the database for real, instead of in a transaction that's
/// rolled back at the end. For what a transaction can't show, such as a copy of the database's
/// file. Such a test names a database of its own with `DATABASE_URL` and migrates it itself.
pub fn committing() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        // Tests must never reach a real AI service configured in `.env`.
        ("AI_API_URL", ""),
        ("AI_API_KEY", ""),
        ("AI_MODEL", ""),
        ("BCRYPT_ROUNDS", "4"),
        ("BROADCAST_CONNECTION", "discard"),
        ("CACHE_STORE", "memory"),
        ("CONTENT_PATH", "tests/fixtures/content"),
        ("FEATURE_STORE", "memory"),
        ("INERTIA_SSR", "false"),
        ("MAIL_MAILER", "log"),
        // Tests must never reach a real mail provider configured in `.env`.
        ("MAIL_FROM_ADDRESS", "hello@example.com"),
        ("MAIL_HOST", ""),
        ("MAILGUN_DOMAIN", ""),
        ("MAILGUN_SECRET", ""),
        ("OTEL_SDK_DISABLED", "true"),
        ("QUEUE_CONNECTION", "sync"),
        ("SEARCH_ENGINE", "database"),
        ("SESSION_DRIVER", "memory"),
        // Tests expect the site in English, whatever `.env` says.
        ("SITE_LOCALE", "en"),
        ("SMS_SENDER", "log"),
        ("WORKFLOW_STORE", "memory"),
    ])
}
