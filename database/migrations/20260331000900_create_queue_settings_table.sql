CREATE TABLE IF NOT EXISTS queue_settings (
    queue_name TEXT PRIMARY KEY,
    is_paused BOOLEAN NOT NULL DEFAULT FALSE,
    concurrency INTEGER NOT NULL DEFAULT 2,
    rate_limit_per_minute INTEGER NOT NULL DEFAULT 30,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO queue_settings (queue_name, is_paused, concurrency, rate_limit_per_minute)
VALUES ('default', FALSE, 2, 30)
ON CONFLICT (queue_name) DO NOTHING;
