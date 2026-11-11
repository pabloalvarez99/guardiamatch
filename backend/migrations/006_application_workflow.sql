ALTER TABLE applications ADD COLUMN version INTEGER NOT NULL DEFAULT 0;
CREATE TABLE application_events (
 id BIGSERIAL PRIMARY KEY,
 application_id BIGINT NOT NULL REFERENCES applications(id),
 actor_id BIGINT NOT NULL REFERENCES users(id),
 previous_status TEXT NOT NULL,
 next_status TEXT NOT NULL,
 created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX application_events_application_idx ON application_events(application_id,id);
