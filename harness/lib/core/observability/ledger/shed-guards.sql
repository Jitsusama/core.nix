-- A row older than what a shedding took is not written again. A log
-- read whole again, as a grown one with nothing carried is, gives the
-- ledger every row it ever held, and a shed turn written again would
-- be billed beside the row it was rolled into. Triggers rather than a
-- check in the store, so that a session on older code obeys them too.
-- With no mark the comparison is null and the row is written, and so is
-- a row whose time reads as no day, which no shedding ever took.
CREATE TRIGGER IF NOT EXISTS turns_not_shed BEFORE INSERT ON turns
WHEN NEW.rolled IS NULL
	AND NEW.timestamp GLOB '[12][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]T*'
	AND NEW.timestamp < (SELECT before FROM shed_marks WHERE what = 'turns')
BEGIN SELECT RAISE(IGNORE); END;

CREATE TRIGGER IF NOT EXISTS tool_calls_not_shed BEFORE INSERT ON tool_calls
WHEN NEW.timestamp GLOB '[12][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]T*'
	AND NEW.timestamp < (SELECT before FROM shed_marks WHERE what = 'calls')
BEGIN SELECT RAISE(IGNORE); END;

CREATE TRIGGER IF NOT EXISTS inner_calls_not_shed BEFORE INSERT ON inner_calls
WHEN NEW.timestamp GLOB '[12][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]T*'
	AND NEW.timestamp < (SELECT before FROM shed_marks WHERE what = 'calls')
BEGIN SELECT RAISE(IGNORE); END;

CREATE TRIGGER IF NOT EXISTS dropped_calls_not_shed
BEFORE INSERT ON dropped_calls
WHEN NEW.dropped_at_timestamp GLOB '[12][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]T*'
	AND NEW.dropped_at_timestamp
		< (SELECT before FROM shed_marks WHERE what = 'calls')
BEGIN SELECT RAISE(IGNORE); END;
