CREATE TABLE users (
  id INTEGER PRIMARY KEY, email TEXT NOT NULL, password_digest TEXT NOT NULL,
  display_name TEXT, birth_date DATE, weight_kg DECIMAL, height_cm DECIMAL, created_at DATETIME, updated_at DATETIME
);
CREATE TABLE water_entries (
  id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL REFERENCES users(id),
  milliliters INTEGER, created_at DATETIME, updated_at DATETIME
);
CREATE TABLE sleep_entries (
  id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL REFERENCES users(id),
  day DATE, minutes INTEGER, created_at DATETIME, updated_at DATETIME
);
CREATE TABLE workouts (
  id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL REFERENCES users(id),
  kind TEXT, started_at DATETIME, finished_at DATETIME, paused_at DATETIME, paused_duration_ms INTEGER,
  planned_exercises JSON, distance_km DECIMAL, run_duration INTEGER, created_at DATETIME, updated_at DATETIME
);
CREATE TABLE lifting_sets (
  id INTEGER PRIMARY KEY, workout_id INTEGER NOT NULL REFERENCES workouts(id),
  exercise TEXT, reps INTEGER, weight DECIMAL, created_at DATETIME, updated_at DATETIME
);
CREATE TABLE weekly_workout_templates (
  id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL REFERENCES users(id),
  weekday INTEGER, exercise_names JSON, created_at DATETIME, updated_at DATETIME
);
CREATE TABLE lab_results (
  id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL REFERENCES users(id),
  indicator TEXT, unit TEXT, value DECIMAL, measured_on DATE, created_at DATETIME, updated_at DATETIME
);

-- Both fixture accounts use the test-only password test-password-1234.
INSERT INTO users VALUES
  (10, 'test@example.com', '$2a$04$TUFq413Kw2JHNKZxjHh9GeFXhUP.Nt3qQ1cfjGsCssyqsBMURIMW6', 'Pessoa Teste', '1990-06-02', 75.25, 170, '2026-11-24 12:45:00.123456', '2026-11-25 12:45:00.654321'),
  (11, 'other@example.com', '$2a$04$TUFq413Kw2JHNKZxjHh9GeFXhUP.Nt3qQ1cfjGsCssyqsBMURIMW6', NULL, NULL, NULL, NULL, '2026-11-24 12:45:00', '2026-11-24 12:45:00');
INSERT INTO water_entries VALUES (15, 10, 300, '2026-11-25 02:59:59.999999', '2026-11-25 02:59:59.999999');
INSERT INTO sleep_entries VALUES (20, 10, '2026-11-24', 450, '2026-11-24 12:45:00', '2026-11-24 12:45:00');
INSERT INTO workouts VALUES (25, 11, 'strength', '2026-11-24 12:45:00.123456', NULL, '2026-11-24 12:55:00.123456', 17000, '["Supino"]', NULL, NULL, '2026-11-24 12:45:00', '2026-11-24 12:55:00');
INSERT INTO lifting_sets VALUES (30, 25, 'Supino', 6, 27.125, '2026-11-24 12:46:00', '2026-11-24 12:46:00');
INSERT INTO weekly_workout_templates VALUES (35, 11, 2, '["Supino"]', '2026-11-24 12:44:00', '2026-11-24 12:44:00');
INSERT INTO lab_results VALUES (40, 10, 'Glicemia', 'mg/dL', 89.5, '2026-11-24', '2026-11-24 12:44:00', '2026-11-24 12:44:00');
