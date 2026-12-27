CREATE TABLE companies (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL
);

CREATE UNIQUE INDEX companies_name_unique ON companies (name COLLATE NOCASE);

CREATE TABLE entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    company_id INTEGER,
    company_name TEXT NOT NULL,
    started_at_ms INTEGER NOT NULL,
    stopped_at_ms INTEGER NOT NULL,
    duration_seconds INTEGER NOT NULL,
    note TEXT,
    FOREIGN KEY (company_id) REFERENCES companies(id) ON DELETE SET NULL
);

CREATE INDEX entries_started_at_ms ON entries (started_at_ms);
CREATE INDEX entries_company_id ON entries (company_id);

CREATE TABLE settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    always_on_top INTEGER NOT NULL DEFAULT 0,
    compact INTEGER NOT NULL DEFAULT 0,
    last_company_id INTEGER,
    window_x INTEGER,
    window_y INTEGER
);

INSERT INTO settings (id, always_on_top, compact, last_company_id, window_x, window_y)
VALUES (1, 0, 0, NULL, NULL, NULL);

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY
);
