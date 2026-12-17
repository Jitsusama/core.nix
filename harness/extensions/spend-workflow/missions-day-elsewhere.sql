-- What each quest's sessions on other machines said they took on the
-- day :from falls on, a moment in milliseconds. A session says a
-- day's count, and a day is the day on its own machine, so this is
-- that machine's day of the same date, which may begin or end hours
-- apart from the UTC day the logs here are counted by.
SELECT quest, COALESCE(SUM(cost), 0) AS cost
FROM spend_elsewhere
WHERE day = strftime('%Y-%m-%d', :from / 1000.0, 'unixepoch')
GROUP BY quest
