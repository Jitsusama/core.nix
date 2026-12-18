//! The memory store: its facts dumped as SQL text, so a change reads as a
//! diff, and merged back on restore.
//!
//! The dump is the one Python's sqlite3 iterdump writes, statement for
//! statement, so a chain sealed before this was Rust holds the same text a
//! backup writes now, and a dump from either seeds a store through either.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use rusqlite::config::DbConfig;
use rusqlite::limits::Limit;
use rusqlite::types::Value;
use rusqlite::{Connection, OpenFlags};

use crate::error::{Doing, Error, Result};

/// A fact, as the columns it has and each one's value, in column order.
pub type Fact = Vec<(String, Value)>;

/// The columns a fact is known by: two facts with the same scope and text
/// are the same fact.
const FACT_KEY: [&str; 2] = ["scope", "text"];

/// A database opened only to read, so a live pi session writing it is
/// never disturbed.
fn reading(database: &Path) -> Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    Ok(Connection::open_with_flags(database, flags)?)
}

/// A database opened to write, in memory when there's no path, enforcing
/// no foreign keys. The bundled SQLite enforces them by default, where
/// Python's sqlite3 never did, and a dump writes its tables in name order,
/// a referencing one before what it refers to, so a dump either wrote
/// seeds a store as it did through Python.
///
/// A dump is run as it is written, and it comes from a remote others may
/// be able to push to, where nothing vouches for a bundle (home.nix), as
/// a restore reads the dump and before it changes anything. So two ways
/// out of the store being written are shut:
///
/// - It may attach no other database: with one to attach, ATTACH and
///   VACUUM INTO write a file wherever the account can.
/// - It may not reach SQLite's tokenizers. The Nix build links nixpkgs'
///   SQLite (package.nix), which is built with `fts3_tokenizer` on, and
///   that function takes from its caller an address SQLite then calls.
///
/// These are the two found, not a proof there are no more, and no fence
/// on what a dump says. A dump may still make triggers and views a seeded
/// store keeps, one of which could stop `keep_scopes` taking out what a
/// restore of one quest wasn't asked for; it is run once to be read and
/// again to seed, and could answer the two differently; and it may take
/// as long and as much memory as it likes. What it says of the facts
/// themselves a restore takes as said. Holding a dump to the few
/// statements one is made of, or the chain to a signature, would close
/// these, and neither is done yet.
fn writing(database: Option<&Path>) -> Result<Connection> {
    let connection = match database {
        Some(path) => Connection::open(path)?,
        None => Connection::open_in_memory()?,
    };
    connection.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0)?;
    connection.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_FTS3_TOKENIZER, false)?;
    connection.pragma_update(None, "foreign_keys", false)?;
    Ok(connection)
}

/// Run a backup's dump, the one text from the remote a restore runs.
///
/// SQLite's own words alone, as "too many attached databases", say nothing
/// of what was met, and a disk with no room fails here as a forged dump
/// does, so the words name both. SQLite's can carry text the dump chose,
/// which is said with nothing a terminal would act on.
fn run_dump(connection: &Connection, dump: &str) -> Result<()> {
    connection.execute_batch(dump).map_err(|error| {
        let said: String = error
            .to_string()
            .chars()
            .map(|letter| if letter.is_control() { '?' } else { letter })
            .collect();
        Error::Refused(format!(
            "the backup's memory dump didn't run: {said}. A dump this program wrote runs \
             as it is, so either this machine can't write its store, as with no room left, \
             or the chain isn't one it wrote: others may be able to push to the remote, so \
             find where this chain came from before restoring from it"
        ))
    })
}

/// The memory facts as SQL text.
pub fn dump_memory(database: &Path) -> Result<Vec<u8>> {
    Ok(dump_of(&memory_statements(database)?))
}

/// The statements the memory facts' dump is made of, in its order: a fact
/// is one of them, so a dump can be read a fact at a time (scanned.rs).
pub fn memory_statements(database: &Path) -> Result<Vec<String>> {
    dump_statements(&reading(database)?)
}

/// The dump these statements make: each, and a line break after it.
pub fn dump_of(statements: &[String]) -> Vec<u8> {
    let mut dump = String::new();
    for statement in statements {
        dump.push_str(statement);
        dump.push('\n');
    }
    dump.into_bytes()
}

/// Quoted as an identifier.
fn quoted_name(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// Quoted as a string.
fn quoted_value(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// A value as Python's `str()` writes it into a statement by itself, for the
/// autoincrement counters' names and values, which are only ever text and
/// integers: a number as its digits, and nothing as None. A real or a blob
/// is written near enough to Python's to read, though not byte for byte.
fn written(value: &Value) -> String {
    match value {
        Value::Null => "None".to_owned(),
        Value::Integer(number) => number.to_string(),
        Value::Real(number) => format!("{number:?}"),
        Value::Text(text) => text.clone(),
        Value::Blob(bytes) => format!("b{:?}", String::from_utf8_lossy(bytes)),
    }
}

/// The statements a database's dump is made of, in order: its tables,
/// each followed by its rows, then its indexes, triggers and views, all in
/// one transaction, the autoincrement counters last.
fn dump_statements(connection: &Connection) -> Result<Vec<String>> {
    let mut statements = Vec::new();
    let violated = connection
        .prepare("PRAGMA foreign_key_check")?
        .query([])?
        .next()?
        .is_some();
    if violated {
        statements.push("PRAGMA foreign_keys=OFF;".to_owned());
    }
    statements.push("BEGIN TRANSACTION;".to_owned());

    let tables: Vec<(String, String)> = connection
        .prepare(
            r#"SELECT "name", "sql" FROM "sqlite_master" WHERE "sql" NOT NULL AND "type" == 'table' ORDER BY "name""#,
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut writable_schema = false;
    let mut sequence = Vec::new();
    for (table, sql) in tables {
        if table == "sqlite_sequence" {
            sequence.push(r#"DELETE FROM "sqlite_sequence";"#.to_owned());
            let mut rows = connection.prepare(r#"SELECT * FROM "sqlite_sequence";"#)?;
            let counters = rows.query_map([], |row| {
                Ok((row.get::<_, Value>(0)?, row.get::<_, Value>(1)?))
            })?;
            for counter in counters {
                let (name, value) = counter?;
                sequence.push(format!(
                    r#"INSERT INTO "sqlite_sequence" VALUES({},{});"#,
                    quoted_value(&written(&name)),
                    written(&value)
                ));
            }
            continue;
        } else if table == "sqlite_stat1" {
            statements.push(r#"ANALYZE "sqlite_master";"#.to_owned());
        } else if table.starts_with("sqlite_") {
            continue;
        } else if sql.starts_with("CREATE VIRTUAL TABLE") {
            if !writable_schema {
                writable_schema = true;
                statements.push("PRAGMA writable_schema=ON;".to_owned());
            }
            statements.push(format!(
                "INSERT INTO sqlite_master(type,name,tbl_name,rootpage,sql)VALUES('table',{0},{0},0,{1});",
                quoted_value(&table),
                quoted_value(&sql)
            ));
        } else {
            statements.push(format!("{sql};"));
        }

        // SQLite quotes each value itself, so every value reads back as it
        // was, whatever its type.
        let name = quoted_name(&table);
        let columns: Vec<String> = connection
            .prepare(&format!("PRAGMA table_info({name})"))?
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<rusqlite::Result<_>>()?;
        let values = columns
            .iter()
            .map(|column| format!("||quote({})||", quoted_name(column)))
            .collect::<Vec<_>>()
            .join("','");
        let select = format!(
            "SELECT 'INSERT INTO {} VALUES('{values}')' FROM {name};",
            name.replace('\'', "''")
        );
        let mut rows = connection.prepare(&select)?;
        for row in rows.query_map([], |row| row.get::<_, String>(0))? {
            statements.push(format!("{};", row?));
        }
    }

    let mut others = connection.prepare(
        r#"SELECT "sql" FROM "sqlite_master" WHERE "sql" NOT NULL AND "type" IN ('index', 'trigger', 'view')"#,
    )?;
    for sql in others.query_map([], |row| row.get::<_, String>(0))? {
        statements.push(format!("{};", sql?));
    }
    if writable_schema {
        statements.push("PRAGMA writable_schema=OFF;".to_owned());
    }
    statements.extend(sequence);
    statements.push("COMMIT;".to_owned());
    Ok(statements)
}

/// The backup's facts missing here, oldest first, as the columns both
/// stores share. They come from the given scopes, or all of them. Ids are
/// left to the local store, which numbers them after its own.
pub fn new_memory(
    database: &Path,
    dump: &str,
    scopes: Option<&BTreeSet<String>>,
) -> Result<Vec<Fact>> {
    let theirs = writing(None)?;
    run_dump(&theirs, dump)?;
    keep_scopes(&theirs, scopes)?;
    if !database.is_file() {
        return facts(&theirs, "select * from facts");
    }
    let mine = reading(database)?;
    let local_columns = column_names(&mine)?;
    let their_columns = column_names(&theirs)?;
    let shared: Vec<&String> = local_columns
        .iter()
        .filter(|name| their_columns.contains(name) && *name != "id")
        .collect();
    let has = |wanted: &str| shared.iter().any(|name| *name == wanted);
    if !(FACT_KEY.iter().all(|key| has(key)) && has("created_at")) {
        return Err(Error::Refused(
            "the backup's facts have no scope, text or created_at".to_owned(),
        ));
    }
    let mut known: BTreeSet<(Key, Key)> = mine
        .prepare("select scope, text from facts")?
        .query_map([], |row| {
            Ok((
                Key::from(row.get::<_, Value>(0)?),
                Key::from(row.get::<_, Value>(1)?),
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let order = if their_columns.iter().any(|name| name == "id") {
        "created_at, id"
    } else {
        "created_at"
    };
    let names = shared
        .iter()
        .map(|name| name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let mut fresh = Vec::new();
    for fact in facts(
        &theirs,
        &format!("select {names} from facts order by {order}"),
    )? {
        let value = |wanted: &str| {
            fact.iter()
                .find(|(name, _)| name == wanted)
                .map(|(_, value)| Key::from(value.clone()))
                .expect("the shared columns hold the key")
        };
        if known.insert((value("scope"), value("text"))) {
            fresh.push(fact);
        }
    }
    Ok(fresh)
}

/// A value as a fact's key compares it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Null,
    Integer(i64),
    Real(u64),
    Text(String),
    Blob(Vec<u8>),
}

impl From<Value> for Key {
    fn from(value: Value) -> Key {
        match value {
            Value::Null => Key::Null,
            Value::Integer(number) => Key::Integer(number),
            Value::Real(number) => Key::Real(number.to_bits()),
            Value::Text(text) => Key::Text(text),
            Value::Blob(bytes) => Key::Blob(bytes),
        }
    }
}

/// The names of the facts table's columns, in order.
fn column_names(connection: &Connection) -> Result<Vec<String>> {
    Ok(connection
        .prepare("pragma table_info(facts)")?
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<rusqlite::Result<_>>()?)
}

/// The facts a query selects, each with its columns' names.
fn facts(connection: &Connection, query: &str) -> Result<Vec<Fact>> {
    let mut statement = connection.prepare(query)?;
    let names: Vec<String> = statement.column_names().map(str::to_owned).collect();
    let mut rows = statement.query([])?;
    let mut facts = Vec::new();
    while let Some(row) = rows.next()? {
        let mut fact = Vec::with_capacity(names.len());
        for (index, name) in names.iter().enumerate() {
            fact.push((name.clone(), row.get::<_, Value>(index)?));
        }
        facts.push(fact);
    }
    Ok(facts)
}

/// Add the facts to the local store, which numbers them after its own.
pub fn append_facts(database: &Path, facts: &[Fact]) -> Result<()> {
    let Some(first) = facts.first() else {
        return Ok(());
    };
    let names: Vec<&str> = first.iter().map(|(name, _)| name.as_str()).collect();
    let marks = vec!["?"; names.len()].join(", ");
    let inserted = format!("insert into facts ({}) values ({marks})", names.join(", "));
    let mut connection = writing(Some(database))?;
    let transaction = connection.transaction()?;
    {
        let mut statement = transaction.prepare(&inserted)?;
        for fact in facts {
            statement.execute(rusqlite::params_from_iter(
                fact.iter().map(|(_, value)| value),
            ))?;
        }
    }
    transaction.commit()?;
    Ok(())
}

/// Drop every fact outside the given scopes; None keeps them all.
fn keep_scopes(connection: &Connection, scopes: Option<&BTreeSet<String>>) -> Result<()> {
    let Some(scopes) = scopes else {
        return Ok(());
    };
    let marks = vec!["?"; scopes.len()].join(", ");
    connection.execute(
        &format!("delete from facts where scope not in ({marks})"),
        rusqlite::params_from_iter(scopes),
    )?;
    Ok(())
}

/// Make a new store, the backup's as it was, ids and all. It holds only the
/// given scopes' facts when there are any.
pub fn seed_memory(database: &Path, dump: &str, scopes: Option<&BTreeSet<String>>) -> Result<()> {
    let parent = database.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).doing(|| format!("making {}", parent.display()))?;
    let name = database.file_name().unwrap_or_default().to_string_lossy();
    let scratch = database.with_file_name(format!(".{name}.restoring"));
    match fs::remove_file(&scratch) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            return Err(error).doing(|| format!("removing {}", scratch.display()));
        }
        _ => {}
    }
    let seeded = writing(Some(&scratch)).and_then(|connection| {
        run_dump(&connection, dump)?;
        keep_scopes(&connection, scopes)
    });
    if let Err(error) = seeded {
        // Whatever a refused dump got as far as writing is nobody's store.
        let _ = fs::remove_file(&scratch);
        return Err(error);
    }
    fs::rename(&scratch, database).doing(|| format!("moving {} into place", database.display()))
}

/// A consistent copy of a database a live session may be writing.
pub fn copy_database(source: &Path, target: &Path) -> Result<()> {
    let from = reading(source)?;
    let mut to = writing(Some(target))?;
    let backup = rusqlite::backup::Backup::new(&from, &mut to)?;
    // Every page in one step, as a copy of a store this size takes no time
    // and a step at a time would let a writer restart it. A store a writer
    // holds is tried again a moment later.
    loop {
        match backup.step(-1)? {
            rusqlite::backup::StepResult::Done => return Ok(()),
            rusqlite::backup::StepResult::More => {}
            _ => std::thread::sleep(std::time::Duration::from_millis(250)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;
    use crate::testing::SCHEMA;

    /// A store holding facts whose texts need quoting, and one deleted, so
    /// its counter runs ahead of its rows, with the index pi's store has.
    fn awkward_store(path: &Path) {
        let connection = Connection::open(path).unwrap();
        connection.execute_batch(SCHEMA).unwrap();
        connection
            .execute_batch(
                "insert into facts (scope, text, created_at) values ('quest:Q', 'it''s \"quoted\"', 1);
                 insert into facts (scope, text, source, created_at, last_recalled_at)
                     values ('global', 'line one
line two, café ✓', 'pi', 2, 5);
                 insert into facts (scope, text, created_at) values ('global', 'gone', 3);
                 delete from facts where text = 'gone';
                 create index facts_scope_status on facts (scope, status);",
            )
            .unwrap();
    }

    #[test]
    fn the_dump_is_the_one_python_wrote() {
        let scratch = Scratch::new().unwrap();
        let store = scratch.join("memory.db");
        awkward_store(&store);

        let dump = dump_memory(&store).unwrap();

        assert_eq!(
            String::from_utf8(dump).unwrap(),
            include_str!("../tests/python-dump.sql")
        );
    }

    #[test]
    fn a_dump_whose_table_refers_to_one_after_it_seeds_a_store() {
        let scratch = Scratch::new().unwrap();
        let original = scratch.join("original.db");
        let seeded = scratch.join("seeded.db");
        awkward_store(&original);
        // Named before facts, so its row is written before the fact it
        // names.
        Connection::open(&original)
            .unwrap()
            .execute_batch(
                "create table citations (fact integer references facts (id));
                 insert into citations values (1);",
            )
            .unwrap();
        let dump = String::from_utf8(dump_memory(&original).unwrap()).unwrap();

        seed_memory(&seeded, &dump, None).unwrap();

        assert_eq!(dump_memory(&seeded).unwrap(), dump.into_bytes());
    }

    #[test]
    fn a_dump_python_wrote_seeds_a_store_as_it_was() {
        let scratch = Scratch::new().unwrap();
        let seeded = scratch.join("seeded.db");
        let original = scratch.join("original.db");
        awkward_store(&original);

        seed_memory(&seeded, include_str!("../tests/python-dump.sql"), None).unwrap();

        assert_eq!(
            dump_memory(&seeded).unwrap(),
            dump_memory(&original).unwrap()
        );
    }

    /// What a restore says of a dump with `planting` after its last line,
    /// read and then seeded into `seeded`.
    fn restored_with(scratch: &Scratch, seeded: &Path, planting: &str) -> [String; 2] {
        let dump = format!("{}{planting}\n", include_str!("../tests/python-dump.sql"));
        let said =
            |result: Result<()>| result.map_or_else(|error| error.to_string(), |()| String::new());
        [
            said(new_memory(&scratch.join("memory.db"), &dump, None).map(|_| ())),
            said(seed_memory(seeded, &dump, None)),
        ]
    }

    #[test]
    fn a_dump_that_names_a_file_to_write_is_refused_and_writes_none() {
        let scratch = Scratch::new().unwrap();
        let planted = scratch.join("planted");
        let seeded = scratch.join("seeded.db");
        let plantings = [
            format!(
                "ATTACH DATABASE '{}' AS planted; CREATE TABLE planted.t (v);",
                planted.display()
            ),
            format!("VACUUM INTO '{}';", planted.display()),
        ];

        for planting in plantings {
            for said in restored_with(&scratch, &seeded, &planting) {
                assert!(
                    said.starts_with("the backup's memory dump didn't run"),
                    "a restore took {planting}, saying {said:?}"
                );
            }
            assert!(!planted.exists(), "{planting} wrote its file");
            assert!(!seeded.exists(), "{planting} left a store in place");
            assert_eq!(
                fs::read_dir(scratch.path()).unwrap().count(),
                0,
                "{planting} left something beside where the store goes"
            );
        }
    }

    #[test]
    fn a_dump_that_asks_sqlite_for_a_tokenizer_is_refused() {
        let scratch = Scratch::new().unwrap();
        let seeded = scratch.join("seeded.db");

        // The function takes the address of a tokenizer from the dump,
        // which SQLite calls once a table names it; this names it to no
        // table, so nothing is called where the function is still on.
        let planting = "SELECT fts3_tokenizer('planted', x'0100000000000000');";
        //
        // Only a SQLite built with the function on by default, as the one
        // the Nix build links is, fails this without the switch: the one
        // cargo bundles refuses the function either way.
        for said in restored_with(&scratch, &seeded, planting) {
            assert!(
                said.starts_with("the backup's memory dump didn't run")
                    && said.contains("fts3tokenize disabled"),
                "a restore let a dump reach SQLite's tokenizers, saying {said:?}"
            );
        }
        assert!(!seeded.exists(), "a refused dump left a store in place");
    }

    #[test]
    fn a_dump_that_fails_is_told_in_words_it_did_not_choose() {
        let scratch = Scratch::new().unwrap();
        let seeded = scratch.join("seeded.db");

        // A failing statement can name what SQLite then says of it, here
        // with the escape that clears a terminal's screen.
        let planting = "SELECT 1 FROM \"\u{1b}[2Jall is well\";";
        for said in restored_with(&scratch, &seeded, planting) {
            assert!(
                said.contains("[2Jall is well") && !said.contains('\u{1b}'),
                "a restore said the dump's own bytes: {said:?}"
            );
        }
    }
}
