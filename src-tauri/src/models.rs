#[derive(Debug, serde::Serialize)]
pub struct Application {
    pub id: i32,
    pub company: String,
    pub position: String,
    pub website: Option<String>,
    pub job_description: Option<String>,
    pub username: Option<String>,
    pub status: String,
    pub resume: Option<i32>,
    pub notes: Option<String>,
    pub refer: Option<String>,
    pub apply_date: String,
    pub location: Option<String>,
    pub salary_range: Option<String>,
    pub portal: Option<String>,
    pub work_mode: Option<String>,
    pub resume_label: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct ApplicationInput {
    pub company: String,
    pub position: String,
    pub website: Option<String>,
    pub job_description: Option<String>,
    pub username: Option<String>,
    pub status: String,
    pub resume: Option<i32>,
    pub notes: Option<String>,
    pub refer: Option<String>,
    pub apply_date: String,
    pub location: Option<String>,
    pub salary_range: Option<String>,
    pub portal: Option<String>,
    pub work_mode: Option<String>
}

#[derive(Debug, serde::Serialize)]
pub struct AppEvent {
    pub id: i32,
    pub status: Option<String>,
    pub note: Option<String>,
    pub date: String,
}