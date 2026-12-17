-- What a ledger whose sessions are numbers keeps under the names its
-- tables had, so that every statement written against the first shape
-- reads true: each old name is a view giving every old column, the
-- session's id as its text. The view of turns is made beside these
-- from the columns its table holds, and so are the triggers that
-- refuse a write through an old name (numbered.ts).
CREATE VIEW tool_calls AS
SELECT r.digest, s.session_id, r.entry_id, r.call_id, r.timestamp, r.name,
	r.args_digest, r.path, r.result_chars, r.result_digest, r.is_error,
	r.verifier_kind
FROM tool_call_rows AS r JOIN sessions AS s ON s.id = r.session;

CREATE VIEW inner_calls AS
SELECT r.digest, s.session_id, r.entry_id, r.outer_call_id, r.timestamp,
	r.name, r.via, r.status, r.duration_ms
FROM inner_call_rows AS r JOIN sessions AS s ON s.id = r.session;

CREATE VIEW dropped_calls AS
SELECT r.digest, s.session_id, r.dropped_at_entry_id, r.dropped_at_timestamp
FROM tool_call_rows AS r JOIN sessions AS s ON s.id = r.session
WHERE r.dropped_at_entry_id IS NOT NULL
UNION ALL
SELECT d.digest, s.session_id, d.dropped_at_entry_id, d.dropped_at_timestamp
FROM dropped_rows AS d JOIN sessions AS s ON s.id = d.session;
