-- A subagent of a run is one row. A store written before that rule may
-- hold duplicates, and the index can't be added over them. They are
-- captured before anything is removed, keeping the latest of each pair
-- where it was: nothing is deleted that is not first copied somewhere it
-- can be recovered from.
--
-- The store runs the whole of it as one step under the file's write
-- lock, and it makes the index only where it is missing: of several
-- that open an old store at once, the first does this and the rest find
-- no duplicate left to copy and the index standing.
CREATE TABLE IF NOT EXISTS runs_superseded AS SELECT * FROM runs WHERE 0;
INSERT INTO runs_superseded SELECT * FROM runs WHERE rowid NOT IN (
	SELECT MAX(rowid) FROM runs GROUP BY run_id, subagent_id
);
DELETE FROM runs WHERE rowid NOT IN (
	SELECT MAX(rowid) FROM runs GROUP BY run_id, subagent_id
);
CREATE UNIQUE INDEX IF NOT EXISTS runs_identity ON runs (run_id, subagent_id);
