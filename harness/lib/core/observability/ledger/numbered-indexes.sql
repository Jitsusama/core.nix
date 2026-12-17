-- The indexes of a ledger whose sessions are numbers, made once its
-- rows are in, a statement a line so each can be made by itself. One
-- index on a turn's session and time stands for the two the first
-- shape kept, since it answers a search by session alone as well.
CREATE INDEX turn_rows_timestamp ON turn_rows (timestamp);
CREATE INDEX turn_rows_session_time ON turn_rows (session, timestamp);
CREATE INDEX tool_call_rows_verifier ON tool_call_rows (verifier_kind);
CREATE INDEX tool_call_rows_args ON tool_call_rows (session, args_digest);
CREATE INDEX tool_call_rows_path ON tool_call_rows (path);
CREATE INDEX tool_call_rows_session_verifier ON tool_call_rows (session, timestamp) WHERE verifier_kind IS NOT NULL;
CREATE INDEX inner_call_rows_session ON inner_call_rows (session, name);
