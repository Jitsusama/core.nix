-- The tables of a ledger whose sessions are numbers (number.ts), beside
-- the small tables it keeps as schema.sql made them. A session's id of
-- 67 characters stood in every row and every session index of the four
-- large tables; here it stands once, in `sessions`, and a row holds
-- the number of that row. The table of turns is not here: it is made
-- from the columns the ledger's own turns hold (numbered.ts).
--
-- `id` is the table's own key, which nothing renumbers: the table is
-- made anew with it, not given it where it stood. A column a session
-- has gained since is not here: shape.ts names it, and it is added as
-- these are made and where a numbered ledger is opened without it.
CREATE TABLE sessions (
	id INTEGER PRIMARY KEY,
	session_id TEXT NOT NULL UNIQUE,
	cwd TEXT,
	repo TEXT,
	quest TEXT,
	first_seen TEXT,
	last_seen TEXT
);
-- The account a turn was served by, once, and a number in each turn.
CREATE TABLE accounts (
	id INTEGER PRIMARY KEY,
	account TEXT NOT NULL UNIQUE
);
-- A tool call, and where it was dropped from its session's context:
-- the mark that was a row of its own in dropped_calls.
CREATE TABLE tool_call_rows (
	digest TEXT PRIMARY KEY,
	session INTEGER NOT NULL,
	entry_id TEXT NOT NULL,
	call_id TEXT NOT NULL,
	timestamp TEXT NOT NULL,
	name TEXT NOT NULL,
	args_digest TEXT NOT NULL,
	path TEXT,
	result_chars INTEGER,
	result_digest TEXT,
	is_error INTEGER,
	verifier_kind TEXT,
	dropped_at_entry_id TEXT,
	dropped_at_timestamp TEXT
);
CREATE TABLE inner_call_rows (
	digest TEXT PRIMARY KEY,
	session INTEGER NOT NULL,
	entry_id TEXT NOT NULL,
	outer_call_id TEXT NOT NULL,
	timestamp TEXT NOT NULL,
	name TEXT NOT NULL,
	via TEXT NOT NULL,
	status TEXT NOT NULL,
	duration_ms INTEGER
);
-- A dropped call's mark whose call the ledger does not hold under the
-- same session, so that no mark is lost for want of a row to stand on.
CREATE TABLE dropped_rows (
	digest TEXT PRIMARY KEY,
	session INTEGER NOT NULL,
	dropped_at_entry_id TEXT NOT NULL,
	dropped_at_timestamp TEXT NOT NULL
);
