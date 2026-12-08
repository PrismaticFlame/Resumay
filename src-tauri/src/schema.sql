CREATE TABLE IF NOT EXISTS resumes (
    id INTEGER PRIMARY KEY,
    label TEXT NOT NULL,
    pdf BLOB NOT NULL,
    latex_source TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS applications (
    id INTEGER PRIMARY KEY,
    company TEXT NOT NULL,
    position TEXT NOT NULL,
    job_description TEXT,
    location TEXT,
    salary_min INTEGER,
    salary_max INTEGER,
    portal TEXT,
    website TEXT,
    username TEXT,
    status TEXT DEFAULT 'applied',
    work_mode TEXT DEFAULT 'on-site',
    resume INTEGER REFERENCES resumes(id),
    notes TEXT,
    refer TEXT,
    apply_date TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS entries (
    id INTEGER PRIMARY KEY,
    section TEXT NOT NULL,
    title TEXT NOT NULL,
    subtitle TEXT,
    dates TEXT,
    sort_order INTEGER DEFAULT 0
);

CREATE TABLE IF NOT EXISTS bullets (
    id INTEGER PRIMARY KEY,
    entry_id INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
    text TEXT NOT NULL,
    sort_order INTEGER DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_applications_resume ON applications(resume);