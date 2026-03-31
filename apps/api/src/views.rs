use althea_core::config::RuntimeConfig;

pub fn landing_page(config: &RuntimeConfig) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>{name}</title>
    <meta
      name="description"
      content="Althea is a Rust-first web service prepared for deployment on Zeabur."
    />
    <link rel="stylesheet" href="/assets/app.css" />
  </head>
  <body>
    <main class="shell">
      <section class="hero">
        <p class="eyebrow">Rust + Axum + PostgreSQL + Zeabur</p>
        <h1>{name}</h1>
        <p class="lede">
          A production-ready service foundation with environment-driven configuration,
          database connectivity, health checks, and room for real product features.
        </p>
        <div class="actions">
          <a href="/api/health">API Health</a>
          <span>Listening on <code>{host}:{port}</code></span>
        </div>
      </section>

      <section class="grid">
        <article>
          <h2>Application</h2>
          <p>Structured modules make it easier to add new domains without rewriting the entrypoint.</p>
        </article>
        <article>
          <h2>Database</h2>
          <p>PostgreSQL is wired through <code>sqlx</code> with startup migrations and health checks.</p>
        </article>
        <article>
          <h2>Deploy</h2>
          <p>Zeabur can build this repository directly from the included Dockerfile.</p>
        </article>
      </section>
    </main>
  </body>
</html>"#,
        name = config.app_name,
        host = config.host,
        port = config.port
    )
}
