CREATE TABLE login_attempts (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    browser bytea NOT NULL CHECK (octet_length(browser) = 32),
    purpose text NOT NULL CHECK (purpose IN ('sign-in', 'export', 'delete', 'close', 'old-login', 'new-login')),
    expires_at timestamptz NOT NULL,
    tries integer NOT NULL DEFAULT 5 CHECK (tries BETWEEN 0 AND 5),
    verifier bytea CHECK (octet_length(verifier) = 32),
    mailbox text,
    member_id uuid REFERENCES members (id) ON DELETE CASCADE,
    customer uuid,
    pair uuid,
    UNIQUE (browser, purpose),
    CHECK (verifier IS NULL OR mailbox IS NOT NULL),
    CHECK (member_id IS NULL OR customer IS NULL)
);
CREATE INDEX login_attempt_expiry ON login_attempts (expires_at);

CREATE TABLE login_rates (
    scope text NOT NULL CHECK (scope IN ('browser', 'destination', 'sender')),
    key bytea NOT NULL CHECK (octet_length(key) = 32),
    expires_at timestamptz NOT NULL,
    requests integer NOT NULL CHECK (requests > 0),
    PRIMARY KEY (scope, key)
);
CREATE INDEX login_rate_expiry ON login_rates (expires_at);

CREATE TABLE pending_login (
    seller uuid NOT NULL,
    customer uuid NOT NULL,
    mailbox text NOT NULL,
    expires_at timestamptz NOT NULL,
    PRIMARY KEY (seller, customer)
);
CREATE INDEX pending_login_lookup ON pending_login (seller, mailbox, expires_at);
CREATE INDEX pending_login_expiry ON pending_login (expires_at);

CREATE TABLE login_conflicts (
    seller uuid NOT NULL,
    customer uuid,
    mailbox text NOT NULL,
    last_seen timestamptz NOT NULL,
    UNIQUE NULLS NOT DISTINCT (seller, customer, mailbox)
);

GRANT SELECT, INSERT, UPDATE, DELETE ON login_attempts, login_rates TO course_web;
GRANT SELECT, DELETE ON pending_login TO course_web;
GRANT SELECT, INSERT, UPDATE, DELETE ON pending_login TO course_jobs;
GRANT SELECT, INSERT, UPDATE ON login_conflicts TO course_web;
GRANT INSERT (seller, customer, login, verified_until) ON members TO course_web;
GRANT INSERT ON sessions, course_grants TO course_web;

CREATE TABLE login_notices (
    seller text NOT NULL,
    customer text NOT NULL,
    stamp uuid NOT NULL DEFAULT gen_random_uuid(),
    seen_at timestamptz NOT NULL,
    PRIMARY KEY (seller, customer)
);
CREATE INDEX login_notice_age ON login_notices (seen_at);
GRANT SELECT ON login_notices TO course_web;

CREATE FUNCTION lock_course_login(seller text, customer text) RETURNS void
LANGUAGE sql SET search_path = pg_catalog
AS $$
    SELECT pg_advisory_xact_lock(hashtextextended(seller || ':' || customer, 77673));
$$;
REVOKE ALL ON FUNCTION lock_course_login(text, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION lock_course_login(text, text) TO course_web;

ALTER FUNCTION queue_course_notice(text, text, text, text, timestamptz)
    RENAME TO queue_course_grant_notice;
REVOKE ALL ON FUNCTION queue_course_grant_notice(text, text, text, text, timestamptz)
    FROM course_web, course_jobs;

CREATE FUNCTION queue_course_notice(
    delivery_environment text, delivery text, seller_id text, customer_id text,
    received timestamptz
) RETURNS boolean
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog
AS $$
BEGIN
    PERFORM public.lock_course_login(seller_id, customer_id);
    IF NOT public.queue_course_grant_notice(
        delivery_environment, delivery, seller_id, customer_id, received
    ) THEN
        RETURN false;
    END IF;

    IF public.course_polar_id(seller_id) AND public.course_polar_id(customer_id) THEN
        INSERT INTO public.login_notices (seller, customer, seen_at)
        VALUES (seller_id, customer_id, received)
        ON CONFLICT (seller, customer) DO UPDATE
        SET stamp = gen_random_uuid(), seen_at = EXCLUDED.seen_at;
        DELETE FROM public.pending_login WHERE seller = seller_id::uuid AND customer = customer_id::uuid;
    END IF;
    DELETE FROM public.login_notices WHERE (seller, customer) IN (
        SELECT seller, customer FROM public.login_notices
        WHERE seen_at < received - interval '24 hours' LIMIT 32 FOR UPDATE SKIP LOCKED
    );
    RETURN true;
END;
$$;

REVOKE ALL ON FUNCTION queue_course_notice(text, text, text, text, timestamptz) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION queue_course_notice(text, text, text, text, timestamptz)
    TO course_web, course_jobs;
