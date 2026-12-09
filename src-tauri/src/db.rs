use rusqlite::{named_params, params, Connection, Result};
use crate::models::{Application, ApplicationInput, AppEvent};

pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    conn.execute_batch(include_str!("migrations/000_base.sql"))?;
    migrate(conn)
}

// ----------------------------------------------
// APPLICATIONS
// ----------------------------------------------

pub fn add_application(conn: &Connection, app: &ApplicationInput) -> Result<i32> {
    conn.execute(
        "INSERT INTO applications (company, position, website, username, status, resume, notes, refer, apply_date, job_description, location, salary_range, portal, work_mode)
        VALUES (:company, :position, :website, :username, :status, :resume, :notes, :refer, :apply_date, :job_description, :location, 
        :salary_range, :portal, :work_mode)",
        named_params! {":company": app.company, ":position": app.position, ":website": app.website, ":username": app.username, 
        ":status": app.status, ":resume": app.resume, ":notes": app.notes, ":refer": app.refer, ":apply_date": app.apply_date, 
        ":job_description": app.job_description, ":location": app.location, ":salary_range": app.salary_range, ":portal": app.portal, 
        ":work_mode": app.work_mode}
    )?;

    return Ok(conn.last_insert_rowid().try_into().unwrap());
}

pub fn list_applications(conn: &Connection) -> Result<Vec<Application>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.company, a.position, a.website, a.username, a.status, a.resume, a.notes, a.refer,
        a.apply_date, a.job_description, a.location, a.salary_range, a.portal, a.work_mode, 
        r.label
        FROM applications a
        LEFT JOIN resumes r ON r.id = a.resume"
    )?;
    let appli_iter = stmt.query_map([], |row| {
        Ok(Application {
            id: row.get::<_, i32>(0)?,
            company: row.get("company")?,
            position: row.get("position")?,
            website: row.get("website")?,
            username: row.get("username")?,
            status: row.get("status")?,
            resume: row.get("resume")?,
            notes: row.get("notes")?,
            refer: row.get("refer")?,
            apply_date: row.get("apply_date")?,
            job_description: row.get("job_description")?,
            location: row.get("location")?,
            salary_range: row.get("salary_range")?,
            portal: row.get("portal")?,
            work_mode: row.get("work_mode")?,
            resume_label: row.get("label")?,
        })
    })?;

    let application_list: Vec<Application> = appli_iter.collect::<Result<Vec<_>, _>>()?;

    Ok(application_list)
}

pub fn update_application(conn: &Connection, id: i32, app: &ApplicationInput) -> Result<usize> {
    let tx = conn.unchecked_transaction()?;

    let old_status: String = tx.query_row(
        "SELECT status FROM applications WHERE id = ?1", [id], |r| r.get(0))?;

    let changed = tx.execute(
        "UPDATE applications
        SET company = :company, position = :position, website = :website, job_description = :job_description,
        username = :username, status = :status, resume = :resume, notes = :notes, refer = :refer, apply_date = :apply_date,
        location = :location, salary_range = :salary_range, portal = :portal, work_mode = :work_mode
        WHERE id = :id",
        named_params! {":company": app.company, ":position": app.position, ":website": app.website, ":username": app.username, 
        ":status": app.status, ":resume": app.resume, ":notes": app.notes, ":refer": app.refer, ":apply_date": app.apply_date, 
        ":job_description": app.job_description, ":location": app.location, ":salary_range": app.salary_range, ":portal": app.portal, 
        ":work_mode": app.work_mode, ":id": id}
    )?;

    if old_status != app.status && app.status != "applied" {
        tx.execute(
            "INSERT INTO application_events (application_id, status, date)
            VALUES (?1, ?2, date('now', 'localtime'))",
            params![id, app.status],
        )?;
    }
    tx.commit()?;
    Ok(changed)
}

pub fn delete_application(conn: &Connection, id: i32) -> Result<(), String> {
    conn.execute("DELETE FROM applications WHERE id = ?1", [id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn count_applications(conn: &Connection) -> Result<i32, String> {
    let count = conn
        .query_row("SELECT COUNT(*) FROM applications", [], |row| {
            row.get::<_, i32>(0)
        })
        .map_err(|e| e.to_string())?;
    Ok(count)
}

pub fn fetch_application_events(conn: &Connection, id: i32) -> Result<Vec<AppEvent>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, status, note, date FROM application_events
        WHERE application_id = ?1 ORDER BY date"
    )?;
    let app_events = stmt.query_map([id], |row| {
        Ok(AppEvent {
            id: row.get::<_, i32>(0)?,
            status: row.get::<_, Option<String>>(1)?,
            note: row.get::<_, Option<String>>(2)?,
            date: row.get::<_, String>(3)?,
        })
    })?;

    let app_event_list: Vec<AppEvent> = app_events.collect::<Result<Vec<_>, _>>()?;

    Ok(app_event_list)
}

// ----------------------------------------------
// RESUMES
// ----------------------------------------------
#[derive(Debug, serde::Serialize)]
pub struct Resume {
    id: i32,
    label: String,
    created_at: Option<String>,
    uses: i64,
}

#[derive(Debug, serde::Serialize)]
pub struct ApplicationSummary {
    id: i32,
    company: String,
    position: String,
    status: String,
    apply_date: String,
}

pub fn add_resumes(
    conn: &Connection,
    label: &str,
    pdf: &[u8],
    latex_source: Option<&str>,
) -> Result<i32> {
    conn.execute(
        "INSERT INTO resumes (label, pdf, latex_source)
        VALUES (?1, ?2, ?3)",
        params![label, pdf, latex_source],
    )?;

    return Ok(conn.last_insert_rowid().try_into().unwrap());
}

pub fn list_resumes(conn: &Connection) -> Result<Vec<Resume>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT r.id, r.label, r.created_at, COUNT(a.id) AS uses
            FROM resumes r
            LEFT JOIN applications a ON a.resume = r.id
            GROUP BY r.id",
    )?;
    let resume_finder = stmt.query_map([], |row| {
        Ok(Resume {
            id: row.get::<_, i32>(0)?,
            label: row.get::<_, String>(1)?,
            created_at: row.get::<_, Option<String>>(2)?,
            uses: row.get::<_, i64>(3)?,
        })
    })?;

    let resume_list: Vec<Resume> = resume_finder.collect::<Result<Vec<_>, _>>()?;

    Ok(resume_list)
}

pub fn fetch_resume(conn: &Connection, id: i32) -> Result<Vec<u8>> {
    conn.query_row("SELECT pdf FROM resumes WHERE id = ?1", [id], |row| {
        row.get::<_, Vec<u8>>(0)
    })
}

pub fn delete_resume(conn: &Connection, id: i32) -> Result<(), String> {
    let changed = conn
        .execute(
            "DELETE FROM resumes WHERE id = ?1
        AND NOT EXISTS (SELECT 1 FROM applications WHERE resume = ?1)",
            [id],
        )
        .map_err(|e| e.to_string())?;
    if changed == 0 {
        return Err("Resume is still attached to an application".to_string());
    }
    Ok(())
}

pub fn count_resumes(conn: &Connection) -> Result<i32, String> {
    let count = conn
        .query_row("SELECT COUNT(*) FROM resumes", [], |row| {
            row.get::<_, i32>(0)
        })
        .map_err(|e| e.to_string())?;
    Ok(count)
}

pub fn fetch_application_summary(
    conn: &Connection,
    resume_id: i32,
) -> Result<Vec<ApplicationSummary>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT id, company, position, status, apply_date
        FROM applications
        WHERE resume = ?1
        ORDER BY apply_date DESC",
    )?;
    let applis = stmt.query_map([resume_id], |row| {
        Ok(ApplicationSummary {
            id: row.get::<_, i32>(0)?,
            company: row.get::<_, String>(1)?,
            position: row.get::<_, String>(2)?,
            status: row.get::<_, String>(3)?,
            apply_date: row.get::<_, String>(4)?,
        })
    })?;

    let application_summary_list: Vec<ApplicationSummary> =
        applis.collect::<Result<Vec<_>, _>>()?;

    Ok(application_summary_list)
}

// ----------------------------------------------
// MIGRATIONS
// ----------------------------------------------

const MIGRATIONS: &[&str] = &[
    include_str!("migrations/001_application_fields.sql"),
    include_str!("migrations/002_events.sql"),
];

pub fn migrate(conn: &Connection) -> Result<(), rusqlite::Error> {
    let tx = conn.unchecked_transaction()?;
    let version: i32 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;

    for (i, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (i + 1) as i32)?;
    }

    tx.commit()
}

