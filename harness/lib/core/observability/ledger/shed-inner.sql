-- How many inner calls of each tool each day held, among the old
-- ledger's of rowids ?1 to ?2 older than ?3, added in the new file to
-- what the day already counts.
INSERT INTO calls_shed (day, source, name, calls, errors)
SELECT date(timestamp, 'localtime'), 'inner', name, COUNT(*),
	COALESCE(SUM(status = 'error'), 0)
FROM old.inner_calls
WHERE rowid >= ?1 AND rowid <= ?2 AND timestamp < ?3
	AND timestamp GLOB '[12][0-9][0-9][0-9]-[01][0-9]-[0-3][0-9]T*'
GROUP BY date(timestamp, 'localtime'), name
ON CONFLICT (day, source, name) DO UPDATE SET
	calls = calls + excluded.calls,
	errors = errors + excluded.errors;
