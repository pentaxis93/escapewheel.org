CREATE TABLE pending_revoke (
    subscription_ref text PRIMARY KEY,
    due_at timestamptz NOT NULL,
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts BETWEEN 0 AND 20),
    leased_until timestamptz,
    requested_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX revoke_due ON pending_revoke (due_at);
GRANT SELECT, UPDATE, DELETE ON pending_revoke TO course_jobs;

-- A separate private remedy queue keeps only the order that needs review.
CREATE TABLE course_refund_review (
    order_ref uuid PRIMARY KEY,
    due_at timestamptz NOT NULL
);
GRANT INSERT ON course_refund_review TO course_jobs;

-- Fence purchase reads that were already in flight when a revocation was
-- confirmed, without retaining its customer or subscription afterward.
CREATE TABLE course_revoke_epoch (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    epoch bigint NOT NULL DEFAULT 0
);
INSERT INTO course_revoke_epoch DEFAULT VALUES;
GRANT SELECT, UPDATE (epoch) ON course_revoke_epoch TO course_jobs;

CREATE FUNCTION course_purchase_epoch(lock_epoch boolean) RETURNS bigint
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog
AS $$
DECLARE
    result bigint;
BEGIN
    IF lock_epoch THEN
        SELECT epoch INTO STRICT result FROM public.course_revoke_epoch FOR SHARE;
    ELSE
        SELECT epoch INTO STRICT result FROM public.course_revoke_epoch;
    END IF;
    RETURN result;
END;
$$;

CREATE FUNCTION course_pending_revoke_refs(refs text[]) RETURNS SETOF text
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog
AS $$
    SELECT subscription_ref FROM public.pending_revoke WHERE subscription_ref = ANY(refs);
$$;
REVOKE ALL ON FUNCTION course_purchase_epoch(boolean), course_pending_revoke_refs(text[]) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION course_purchase_epoch(boolean), course_pending_revoke_refs(text[])
    TO course_web, course_jobs;

CREATE FUNCTION course_retention_deadline(lapse timestamptz) RETURNS timestamptz
LANGUAGE sql IMMUTABLE STRICT SET search_path = pg_catalog
AS $$
    SELECT timezone('UTC', timezone('UTC', lapse) + interval '1 year');
$$;

ALTER TABLE members ADD COLUMN removal_incarnation uuid;
-- The same pre-migration record receives the same opaque incarnation on restore.
UPDATE members SET removal_incarnation = md5('course account:' || id::text)::uuid;
ALTER TABLE members ALTER COLUMN removal_incarnation SET DEFAULT gen_random_uuid();
ALTER TABLE members ALTER COLUMN removal_incarnation SET NOT NULL;
ALTER TABLE members ADD UNIQUE (removal_incarnation);
ALTER TABLE course_removals DROP CONSTRAINT course_removals_scope_check;
ALTER TABLE course_removals ADD CHECK (scope IN ('entry', 'journal', 'account'));

CREATE POLICY removal_owner ON journal_state TO course_owner USING (true);
CREATE POLICY removal_owner ON journal_entries TO course_owner USING (true);

CREATE FUNCTION purge_course_member(person public.members) RETURNS void
LANGUAGE plpgsql SET search_path = pg_catalog
AS $$
BEGIN
    IF public.course_polar_id(person.seller) AND public.course_polar_id(person.customer) THEN
        DELETE FROM public.pending_login WHERE seller = person.seller::uuid
            AND customer = person.customer::uuid;
        DELETE FROM public.login_conflicts WHERE seller = person.seller::uuid
            AND (customer = person.customer::uuid OR mailbox = person.login);
        DELETE FROM public.login_attempts WHERE customer = person.customer::uuid;
    END IF;
    DELETE FROM public.refresh WHERE seller = person.seller AND customer = person.customer;
    DELETE FROM public.login_notices WHERE seller = person.seller AND customer = person.customer;
    DELETE FROM public.members WHERE id = person.id;
END;
$$;
REVOKE ALL ON FUNCTION purge_course_member(public.members) FROM PUBLIC;

CREATE FUNCTION erase_course_member(target uuid, at_time timestamptz, close_account boolean)
RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog
AS $$
DECLARE
    person public.members%ROWTYPE;
BEGIN
    SELECT * INTO person FROM public.members WHERE id = target FOR UPDATE;
    IF NOT FOUND OR (NOT close_account AND
        COALESCE(public.course_retention_deadline(person.confirmed_lapse) > at_time, true))
    THEN
        RETURN false;
    END IF;

    PERFORM set_config('synchronous_commit', 'on', true);
    INSERT INTO public.course_removals (incarnation, scope, generation_cutoff)
    VALUES (person.removal_incarnation, 'account', COALESCE(
        (SELECT generation FROM public.journal_state WHERE member_id = target), 0
    ));

    IF close_account THEN
        INSERT INTO public.pending_revoke (subscription_ref, due_at, requested_at)
        SELECT subscription::text, at_time, at_time FROM public.course_grants WHERE member_id = target
        ON CONFLICT (subscription_ref) DO NOTHING;
    END IF;

    PERFORM public.purge_course_member(person);
    RETURN true;
END;
$$;
REVOKE ALL ON FUNCTION erase_course_member(uuid, timestamptz, boolean) FROM PUBLIC;

CREATE FUNCTION close_course_member(target uuid, at_time timestamptz) RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog
AS $$
    SELECT public.erase_course_member(target, at_time, true);
$$;
CREATE FUNCTION expire_course_member(target uuid, at_time timestamptz) RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog
AS $$
    SELECT public.erase_course_member(target, at_time, false);
$$;
REVOKE ALL ON FUNCTION close_course_member(uuid, timestamptz), expire_course_member(uuid, timestamptz)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION close_course_member(uuid, timestamptz) TO course_web;
GRANT EXECUTE ON FUNCTION expire_course_member(uuid, timestamptz) TO course_web, course_jobs;
GRANT EXECUTE ON FUNCTION lock_course_login(text, text) TO course_jobs;
