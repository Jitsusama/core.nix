-- The old ledger's rows of rowids ?1 to ?2, written into the new file
-- with their sessions as numbers: a statement a table, a blank line
-- between them. Each row keeps its rowid. A tool call takes its
-- dropped mark onto its own row where the mark is of the same session.
INSERT INTO main.tool_call_rows (
	rowid, digest, session, entry_id, call_id, timestamp, name, args_digest,
	path, result_chars, result_digest, is_error, verifier_kind,
	dropped_at_entry_id, dropped_at_timestamp
)
SELECT r.rowid, r.digest,
	(SELECT id FROM main.sessions WHERE session_id = r.session_id),
	r.entry_id, r.call_id, r.timestamp, r.name, r.args_digest, r.path,
	r.result_chars, r.result_digest, r.is_error, r.verifier_kind,
	d.dropped_at_entry_id, d.dropped_at_timestamp
FROM old.tool_calls AS r
LEFT JOIN old.dropped_calls AS d
	ON d.digest = r.digest AND d.session_id = r.session_id
WHERE r.rowid >= ?1 AND r.rowid <= ?2;

INSERT INTO main.inner_call_rows (
	rowid, digest, session, entry_id, outer_call_id, timestamp, name, via,
	status, duration_ms
)
SELECT r.rowid, r.digest,
	(SELECT id FROM main.sessions WHERE session_id = r.session_id),
	r.entry_id, r.outer_call_id, r.timestamp, r.name, r.via, r.status,
	r.duration_ms
FROM old.inner_calls AS r
WHERE r.rowid >= ?1 AND r.rowid <= ?2;

INSERT INTO main.dropped_rows (
	digest, session, dropped_at_entry_id, dropped_at_timestamp
)
SELECT d.digest,
	(SELECT id FROM main.sessions WHERE session_id = d.session_id),
	d.dropped_at_entry_id, d.dropped_at_timestamp
FROM old.dropped_calls AS d
WHERE d.rowid >= ?1 AND d.rowid <= ?2 AND NOT EXISTS (
	SELECT 1 FROM old.tool_calls AS c
	WHERE c.digest = d.digest AND c.session_id = d.session_id
);
