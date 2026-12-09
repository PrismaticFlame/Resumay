CREATE TABLE application_events (
    id INTEGER PRIMARY KEY,
    application_id INTEGER NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    status TEXT,
    note TEXT,
    date TEXT NOT NULL,
    CHECK (status IS NOT NULL OR note IS NOT NULL)
);