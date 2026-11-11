CREATE TABLE guards(id BIGSERIAL PRIMARY KEY, name TEXT NOT NULL, city TEXT NOT NULL, shift TEXT NOT NULL, experience INTEGER NOT NULL CHECK(experience >= 0));
CREATE TABLE jobs(id BIGSERIAL PRIMARY KEY, title TEXT NOT NULL, city TEXT NOT NULL, shift TEXT NOT NULL, salary INTEGER NOT NULL CHECK(salary>0));
CREATE TABLE applications(id BIGSERIAL PRIMARY KEY, guard_id BIGINT NOT NULL REFERENCES guards(id), job_id BIGINT NOT NULL REFERENCES jobs(id), status TEXT NOT NULL DEFAULT 'Interés confirmado', UNIQUE(guard_id,job_id));
INSERT INTO guards(name,city,shift,experience) VALUES ('Carlos Muñoz (demo)','Antofagasta','Noche',6),('Valentina Rojas (demo)','Antofagasta','Día',4),('Andrés Silva (demo)','Calama','Noche',8);
INSERT INTO jobs(title,city,shift,salary) VALUES ('Guardia instalación minera (demo)','Antofagasta','Noche',850000);
