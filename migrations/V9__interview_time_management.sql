-- WP-04: Persistent interview time management & optional per-question timing
-- Strictly additive, non-destructive columns preserving all existing sessions and evaluations.

ALTER TABLE interview_session ADD COLUMN timer_paused INTEGER NOT NULL DEFAULT 0;
ALTER TABLE interview_session ADD COLUMN timer_updated_at TEXT NOT NULL DEFAULT '';
ALTER TABLE session_question ADD COLUMN time_spent_sec INTEGER NOT NULL DEFAULT 0;
