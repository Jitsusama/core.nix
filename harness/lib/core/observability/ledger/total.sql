-- Everything the ledger holds, with the turns that carried no cost
-- counted apart, so a total can say what it is missing. A rolled row
-- counts as the turns it stands for (roll-turns.sql).
SELECT
	SUM(cost_total) AS cost,
	COALESCE(SUM(COALESCE(rolled, 1)), 0) AS turns,
	SUM(CASE WHEN cost_total IS NULL THEN COALESCE(rolled, 1) ELSE 0 END)
		AS unmetered,
	SUM(tokens_cache_write) AS cache_write,
	SUM(cache_write_1h) AS cache_write_1h
FROM turns;
