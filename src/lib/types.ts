

export interface Application {
    id: number;
    company: string;
    position: string;
    website: string | null;
    job_description: string | null;
    username: string | null;
    status: string;
    resume: number | null;
    notes: string | null;
    refer: string | null;
    apply_date: string;
    location: string | null;
    work_mode: string | null;
    salary_range: string | null;
    portal: string | null;
    resume_label?: string | null;
  }

export interface Resume {
    id: number;
    label: string;
    created_at: string;
    uses: number;
  }

export interface ApplicationSummary {
  id: number;
  company: string;
  position: string;
  status: string;
  apply_date: string;
}

export interface AppEvent {
  id: number;
  status: string | null;
  note: string | null;
  date: string;
}