ALTER TABLE guards ADD COLUMN available BOOLEAN NOT NULL DEFAULT true;
ALTER TABLE guards ADD COLUMN bio TEXT NOT NULL DEFAULT '';
ALTER TABLE guards ADD CONSTRAINT guards_experience_max CHECK(experience <= 70);
ALTER TABLE guards ADD CONSTRAINT guards_shift CHECK(shift IN ('Día','Noche'));
