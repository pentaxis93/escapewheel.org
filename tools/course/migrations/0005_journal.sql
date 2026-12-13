CREATE TABLE journal_state (
    member_id uuid PRIMARY KEY REFERENCES members (id) ON DELETE CASCADE,
    incarnation uuid NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    generation bigint NOT NULL DEFAULT 0 CHECK (generation >= 0)
);

CREATE TABLE journal_entries (
    member_id uuid NOT NULL REFERENCES journal_state (member_id) ON DELETE CASCADE,
    lesson bigint NOT NULL CHECK (lesson BETWEEN 1 AND 4294967295),
    saved_at timestamptz NOT NULL,
    revision bigint NOT NULL CHECK (revision > 0),
    generation bigint NOT NULL DEFAULT 0 CHECK (generation >= 0),
    body text NOT NULL CHECK (octet_length(body) <= 65536),
    PRIMARY KEY (member_id, lesson)
);

ALTER TABLE journal_state ENABLE ROW LEVEL SECURITY;
ALTER TABLE journal_state FORCE ROW LEVEL SECURITY;
CREATE POLICY own_journal ON journal_state TO course_web
    USING (member_id = nullif(current_setting('course.member', true), '')::uuid)
    WITH CHECK (member_id = nullif(current_setting('course.member', true), '')::uuid);

ALTER TABLE journal_entries ENABLE ROW LEVEL SECURITY;
ALTER TABLE journal_entries FORCE ROW LEVEL SECURITY;
CREATE POLICY own_entry ON journal_entries TO course_web
    USING (member_id = nullif(current_setting('course.member', true), '')::uuid)
    WITH CHECK (member_id = nullif(current_setting('course.member', true), '')::uuid);

GRANT SELECT, INSERT (member_id), UPDATE (generation) ON journal_state TO course_web;
GRANT SELECT, INSERT, UPDATE (saved_at, revision, generation, body), DELETE
    ON journal_entries TO course_web;

-- Keep the removal record when its member row is gone. It contains no words
-- or membership identifiers. Task 1.8 extends its scopes and replays it.
CREATE TABLE course_removals (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    incarnation uuid NOT NULL,
    lesson bigint CHECK (lesson BETWEEN 1 AND 4294967295),
    scope text NOT NULL CHECK (scope IN ('entry', 'journal')),
    generation_cutoff bigint NOT NULL CHECK (generation_cutoff >= 0),
    CHECK ((scope = 'entry') = (lesson IS NOT NULL))
);
GRANT INSERT (incarnation, lesson, scope, generation_cutoff) ON course_removals TO course_web;
