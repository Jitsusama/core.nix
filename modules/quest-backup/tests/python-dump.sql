BEGIN TRANSACTION;
CREATE TABLE facts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    scope TEXT NOT NULL,
    text TEXT NOT NULL,
    tags TEXT NOT NULL DEFAULT '[]',
    source TEXT,
    status TEXT NOT NULL DEFAULT 'active',
    created_at INTEGER NOT NULL,
    recalled_count INTEGER NOT NULL DEFAULT 0,
    last_recalled_at INTEGER
);
INSERT INTO "facts" VALUES(1,'quest:Q','it''s "quoted"','[]',NULL,'active',1,0,NULL);
INSERT INTO "facts" VALUES(2,'global','line one
line two, café ✓','[]','pi','active',2,0,5);
CREATE INDEX facts_scope_status on facts (scope, status);
DELETE FROM "sqlite_sequence";
INSERT INTO "sqlite_sequence" VALUES('facts',3);
COMMIT;
