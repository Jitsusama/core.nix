-- What each quest's sessions took in this machine's own logs since
-- :from, a moment in milliseconds: every billed turn of a session on
-- the quest, a compaction's and a side call's with an answer's.
SELECT quest, COALESCE(SUM(cost), 0) AS cost
FROM turn_facts
WHERE quest IS NOT NULL
	AND timestamp >= strftime('%Y-%m-%dT%H:%M:%fZ', :from / 1000.0, 'unixepoch')
GROUP BY quest
