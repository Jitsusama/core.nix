-- How many times each quest's sessions called the tool they propose
-- changes with, in this machine's own logs since :from, a moment in
-- milliseconds. It counts every call, a merge or an edit as much as a
-- proposal, and a session that moved between quests counts under
-- each, so it is a sign and no count: a quest that called it here and
-- has no record here of what it proposed has a row that isn't whole.
SELECT sessions.quest AS quest, COUNT(*) AS offers
FROM tool_calls AS calls
JOIN (
	SELECT DISTINCT session_id, quest
	FROM turn_facts
	WHERE timestamp >= strftime('%Y-%m-%dT%H:%M:%fZ', :from / 1000.0, 'unixepoch')
) AS sessions ON sessions.session_id = calls.session_id
WHERE calls.name = 'review_offer'
	AND calls.timestamp >= strftime('%Y-%m-%dT%H:%M:%fZ', :from / 1000.0, 'unixepoch')
GROUP BY sessions.quest
