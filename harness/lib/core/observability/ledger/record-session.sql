-- Record a session, or widen what is known of one already held. A row
-- made for want of one says no time, and takes the times given.
INSERT INTO sessions (
	session_id, cwd, repo, quest, first_seen, last_seen
) VALUES (?, ?, ?, ?, ?, ?)
ON CONFLICT(session_id) DO UPDATE SET
	cwd = excluded.cwd,
	repo = excluded.repo,
	quest = excluded.quest,
	first_seen = MIN(COALESCE(first_seen, excluded.first_seen), excluded.first_seen),
	last_seen = MAX(COALESCE(last_seen, excluded.last_seen), excluded.last_seen);
