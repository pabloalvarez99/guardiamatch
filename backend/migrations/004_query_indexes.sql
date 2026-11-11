-- Support tenant-scoped process queries and periodic session cleanup.
-- user_id uniqueness already indexes guards; token_hash already indexes session lookup.
CREATE INDEX jobs_company_id_idx ON jobs(company_id);
CREATE INDEX applications_job_id_idx ON applications(job_id);
CREATE INDEX sessions_user_id_idx ON sessions(user_id);
CREATE INDEX sessions_expires_at_idx ON sessions(expires_at);
