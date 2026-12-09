ALTER TABLE applications ADD COLUMN location TEXT;
ALTER TABLE applications ADD COLUMN salary_range TEXT;
ALTER TABLE applications ADD COLUMN portal TEXT;
ALTER TABLE applications ADD COLUMN work_mode TEXT DEFAULT 'on_site';
