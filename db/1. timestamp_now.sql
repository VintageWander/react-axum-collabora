create
or replace function timestamp_now (interval_str text default null) returns bigint as $$
declare
    result_ts timestamp with time zone;
    milliseconds bigint;
begin
    -- Get the current timestamp
    if interval_str is not null then
        -- If an interval string is provided, add it to the current time
        result_ts := now() + interval_str::interval;
    else
    -- Otherwise, use the current time
        result_ts := now();
    end if;

    -- Convert the resulting timestamp to milliseconds since epoch.
    -- EXTRACT(EPOCH FROM ...) returns seconds with fractional precision.
    -- Multiplying by 1000 converts it to milliseconds.
    -- Casting to BIGINT will truncate any sub-millisecond precision.
    milliseconds := (extract(epoch from result_ts) * 1000)::bigint;

    return milliseconds;
end;
$$ language plpgsql;