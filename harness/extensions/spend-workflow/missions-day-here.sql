-- What each quest's sessions took in this machine's own logs on one
-- UTC day, from :from up to :to, moments in milliseconds: every billed
-- turn, as missions-here.sql counts them. It is the day a daily count
-- is made of, so a turn at the day's last moment falls in it and one
-- at the next day's first does not.
SELECT quest, COALESCE(SUM(cost), 0) AS cost
FROM turn_facts
WHERE timestamp >= strftime('%Y-%m-%dT%H:%M:%fZ', :from / 1000.0, 'unixepoch')
	AND timestamp < strftime('%Y-%m-%dT%H:%M:%fZ', :to / 1000.0, 'unixepoch')
GROUP BY quest
