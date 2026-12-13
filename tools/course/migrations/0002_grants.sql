ALTER TABLE members ADD COLUMN grant_uncertain boolean NOT NULL DEFAULT false;

CREATE TABLE course_merchant_deployment (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    environment text NOT NULL CHECK (environment IN ('sandbox', 'production'))
);

CREATE FUNCTION bind_course_merchant(requested text) RETURNS void
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog
AS $$
BEGIN
    INSERT INTO public.course_merchant_deployment (environment)
    VALUES (requested) ON CONFLICT (singleton) DO NOTHING;
    IF NOT EXISTS (
        SELECT 1 FROM public.course_merchant_deployment WHERE environment = requested
    ) THEN
        RAISE EXCEPTION 'course merchant environment differs from the deployment';
    END IF;
END;
$$;

CREATE TABLE course_grants (
    subscription uuid PRIMARY KEY,
    member_id uuid NOT NULL REFERENCES members (id) ON DELETE CASCADE,
    order_id uuid NOT NULL,
    benefit_grant uuid NOT NULL,
    valid_until timestamptz NOT NULL,
    lost_at timestamptz
);
CREATE INDEX course_grants_member ON course_grants (member_id);

CREATE SEQUENCE course_refresh_generation AS bigint;

CREATE TABLE refresh (
    seller text NOT NULL,
    customer text NOT NULL,
    revision bigint NOT NULL DEFAULT 1 CHECK (revision > 0),
    due_at timestamptz NOT NULL,
    expedited boolean NOT NULL DEFAULT false,
    term_end timestamptz,
    leased_until timestamptz,
    lease_generation bigint NOT NULL DEFAULT 0 CHECK (lease_generation >= 0),
    attempts integer NOT NULL DEFAULT 0 CHECK (attempts BETWEEN 0 AND 20),
    PRIMARY KEY (seller, customer)
);
CREATE INDEX refresh_due ON refresh (due_at);

CREATE TABLE course_call_reservation (
    expires_at timestamptz NOT NULL,
    calls integer NOT NULL CHECK (calls > 0),
    routine_calls integer NOT NULL CHECK (routine_calls BETWEEN 0 AND calls)
);
CREATE INDEX course_call_reservation_expiry ON course_call_reservation (expires_at);

CREATE FUNCTION course_polar_id(value text) RETURNS boolean
LANGUAGE sql IMMUTABLE STRICT SET search_path = pg_catalog
AS $$
    SELECT value ~ '^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$';
$$;

INSERT INTO refresh (seller, customer, due_at)
SELECT seller, customer, CURRENT_TIMESTAMP FROM members
WHERE course_polar_id(seller) AND course_polar_id(customer);

CREATE FUNCTION schedule_new_course_member() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog
AS $$
BEGIN
    IF public.course_polar_id(NEW.seller) AND public.course_polar_id(NEW.customer) THEN
        INSERT INTO public.refresh (seller, customer, due_at, expedited)
        VALUES (NEW.seller, NEW.customer, CURRENT_TIMESTAMP, true)
        ON CONFLICT (seller, customer) DO UPDATE
        SET due_at = LEAST(refresh.due_at, EXCLUDED.due_at), expedited = true,
            revision = refresh.revision + 1, attempts = 0;
    END IF;
    RETURN NEW;
END;
$$;

REVOKE ALL ON FUNCTION course_polar_id(text) FROM PUBLIC;
REVOKE ALL ON FUNCTION schedule_new_course_member() FROM PUBLIC;
CREATE TRIGGER member_refresh AFTER INSERT ON members
FOR EACH ROW EXECUTE FUNCTION schedule_new_course_member();

CREATE TABLE course_delivery (
    environment text NOT NULL CHECK (environment IN ('sandbox', 'production')),
    delivery_id text NOT NULL CHECK (length(delivery_id) BETWEEN 1 AND 128),
    accepted_at timestamptz NOT NULL,
    PRIMARY KEY (environment, delivery_id)
);
CREATE INDEX course_delivery_age ON course_delivery (accepted_at);

CREATE FUNCTION queue_course_notice(
    delivery_environment text, delivery text, seller_id text, customer_id text,
    received timestamptz
) RETURNS boolean
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog
AS $$
BEGIN
    PERFORM public.bind_course_merchant(delivery_environment);
    INSERT INTO public.course_delivery (environment, delivery_id, accepted_at)
    VALUES (delivery_environment, delivery, received)
    ON CONFLICT (environment, delivery_id) DO UPDATE SET accepted_at = EXCLUDED.accepted_at
    WHERE course_delivery.accepted_at <= received - interval '24 hours';
    IF NOT FOUND THEN
        RETURN false;
    END IF;

    UPDATE public.members SET grant_uncertain = true
    WHERE seller = seller_id AND customer = customer_id;

    INSERT INTO public.refresh (seller, customer, due_at)
    VALUES (seller_id, customer_id, received)
    ON CONFLICT (seller, customer) DO UPDATE
    SET revision = refresh.revision + 1,
        due_at = LEAST(refresh.due_at, received), attempts = 0;
    RETURN true;
END;
$$;

REVOKE ALL ON FUNCTION bind_course_merchant(text) FROM PUBLIC;
REVOKE ALL ON FUNCTION queue_course_notice(text, text, text, text, timestamptz) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION bind_course_merchant(text) TO course_web, course_jobs;
GRANT EXECUTE ON FUNCTION queue_course_notice(text, text, text, text, timestamptz)
    TO course_web, course_jobs;
GRANT SELECT (grant_uncertain), UPDATE (grant_uncertain) ON members TO course_jobs;
GRANT SELECT, INSERT, UPDATE ON course_grants, refresh TO course_jobs;
GRANT DELETE ON refresh TO course_jobs;
GRANT USAGE ON SEQUENCE course_refresh_generation TO course_jobs;
GRANT SELECT, DELETE ON course_delivery TO course_jobs;
GRANT SELECT, INSERT, DELETE ON course_call_reservation TO course_jobs;
