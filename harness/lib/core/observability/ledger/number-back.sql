-- A numbered ledger's rows of rowids ?1 to ?2, written into the new
-- file in the first shape, each session's id as its text again: a
-- statement a table, a blank line between them. A call's dropped mark
-- becomes a row of its own once more, as does a mark that stood alone.
INSERT INTO main.tool_calls (
	rowid, digest, session_id, entry_id, call_id, timestamp, name,
	args_digest, path, result_chars, result_digest, is_error, verifier_kind
)
SELECT r.rowid, r.digest,
	(SELECT session_id FROM old.sessions WHERE id = r.session),
	r.entry_id, r.call_id, r.timestamp, r.name, r.args_digest, r.path,
	r.result_chars, r.result_digest, r.is_error, r.verifier_kind
FROM old.tool_call_rows AS r
WHERE r.rowid >= ?1 AND r.rowid <= ?2;

INSERT INTO main.dropped_calls (
	digest, session_id, dropped_at_entry_id, dropped_at_timestamp
)
SELECT r.digest,
	(SELECT session_id FROM old.sessions WHERE id = r.session),
	r.dropped_at_entry_id, r.dropped_at_timestamp
FROM old.tool_call_rows AS r
WHERE r.rowid >= ?1 AND r.rowid <= ?2 AND r.dropped_at_entry_id IS NOT NULL;

INSERT INTO main.inner_calls (
	rowid, digest, session_id, entry_id, outer_call_id, timestamp, name, via,
	status, duration_ms
)
SELECT r.rowid, r.digest,
	(SELECT session_id FROM old.sessions WHERE id = r.session),
	r.entry_id, r.outer_call_id, r.timestamp, r.name, r.via, r.status,
	r.duration_ms
FROM old.inner_call_rows AS r
WHERE r.rowid >= ?1 AND r.rowid <= ?2;

INSERT INTO main.dropped_calls (
	digest, session_id, dropped_at_entry_id, dropped_at_timestamp
)
SELECT d.digest,
	(SELECT session_id FROM old.sessions WHERE id = d.session),
	d.dropped_at_entry_id, d.dropped_at_timestamp
FROM old.dropped_rows AS d
WHERE d.rowid >= ?1 AND d.rowid <= ?2;
