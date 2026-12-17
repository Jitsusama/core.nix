-- What each quest's sessions on other machines said they took since
-- :from, a moment in milliseconds. A session says a day's count, and a
-- day is the day on its own machine, so the day :from falls on is
-- counted whole: up to a day more than the window, never less. A row
-- a quest and machine, so a quest's row can say which machines' record
-- of what it proposed it would need to be whole.
SELECT quest, machine, COALESCE(SUM(cost), 0) AS cost
FROM spend_elsewhere
WHERE day >= strftime('%Y-%m-%d', :from / 1000.0, 'unixepoch')
GROUP BY quest, machine
