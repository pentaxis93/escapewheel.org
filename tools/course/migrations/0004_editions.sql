CREATE TABLE course_opening_watermark (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    number bigint NOT NULL CHECK (number BETWEEN 0 AND 4294967295)
);

INSERT INTO course_opening_watermark (number)
SELECT COALESCE(max(number), 0) FROM places;

GRANT SELECT, UPDATE (number) ON course_opening_watermark TO course_web;
GRANT SELECT ON _sqlx_migrations TO course_web, course_jobs;

-- Sign-in and the worker share the same merchant call budget. The web role
-- can reserve calls without access to the worker's refresh and delivery rows.
GRANT SELECT, INSERT, DELETE ON course_call_reservation TO course_web;
