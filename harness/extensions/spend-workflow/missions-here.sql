-- What each quest's sessions took in this machine's own logs since
-- :from, a moment in milliseconds: every billed turn, a compaction's
-- and a side call's with an answer's, since each is the mission's
-- spend. A turn whose session named no quest is kept as a row of its
-- own, so the report can say how much went unnamed.
SELECT quest, COALESCE(SUM(cost), 0) AS cost
FROM turn_facts
WHERE timestamp >= strftime('%Y-%m-%dT%H:%M:%fZ', :from / 1000.0, 'unixepoch')
GROUP BY quest
