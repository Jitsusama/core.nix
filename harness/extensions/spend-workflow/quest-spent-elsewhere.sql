-- What each quest's sessions on other machines said they took since
-- :from, a moment in milliseconds. A session says a day's count, and
-- its day is its own machine's, so the day :from falls on is counted
-- whole: up to a day more than was asked, never less.
SELECT quest, COALESCE(SUM(cost), 0) AS cost
FROM spend_elsewhere
WHERE quest IS NOT NULL
	AND day >= strftime('%Y-%m-%d', :from / 1000.0, 'unixepoch')
GROUP BY quest
