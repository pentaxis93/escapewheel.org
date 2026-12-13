CREATE TABLE members (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    seller text NOT NULL,
    customer text NOT NULL,
    login text NOT NULL UNIQUE,
    verified_until timestamptz,
    confirmed_lapse timestamptz,
    UNIQUE (seller, customer)
);

CREATE TABLE places (
    member_id uuid PRIMARY KEY REFERENCES members (id) ON DELETE CASCADE,
    revision bigint NOT NULL DEFAULT 0 CHECK (revision >= 0),
    zone text,
    number bigint CHECK (number BETWEEN 1 AND 4294967295),
    opened date,
    complete boolean NOT NULL DEFAULT false,
    CHECK (
        (zone IS NULL AND number IS NULL AND opened IS NULL AND NOT complete)
        OR (zone IS NOT NULL AND number IS NOT NULL AND opened IS NOT NULL)
    )
);

CREATE FUNCTION create_member_place() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog
AS $$
BEGIN
    INSERT INTO public.places (member_id) VALUES (NEW.id);
    RETURN NEW;
END;
$$;

REVOKE ALL ON FUNCTION create_member_place() FROM PUBLIC;
CREATE TRIGGER member_place AFTER INSERT ON members
FOR EACH ROW EXECUTE FUNCTION create_member_place();

CREATE TABLE sessions (
    digest bytea PRIMARY KEY CHECK (octet_length(digest) = 32),
    member_id uuid NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    idle_until timestamptz NOT NULL,
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz,
    CHECK (idle_until <= expires_at)
);
CREATE INDEX sessions_member ON sessions (member_id);

CREATE TABLE active_edition (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    digest text CHECK (digest ~ '^[0-9a-f]{64}$')
);
INSERT INTO active_edition DEFAULT VALUES;

GRANT SELECT ON members, places, sessions, active_edition TO course_web;
GRANT UPDATE (login) ON members TO course_web;
GRANT UPDATE (revision, zone, number, opened, complete) ON places TO course_web;
GRANT UPDATE (idle_until, revoked_at) ON sessions TO course_web;
-- A shared row lock requires UPDATE privilege on a column.
GRANT UPDATE (singleton) ON active_edition TO course_web;
GRANT SELECT (id, seller, customer, verified_until, confirmed_lapse),
    UPDATE (verified_until, confirmed_lapse) ON members TO course_jobs;
