// pi as a windowed session runs it begins in no other folder than the one
// its launcher names (PI_BEGINS_ONLY_IN). A launcher that fences a
// session's commands to the folder pi works in can't let a record choose
// that folder: told only that nobody watches, pi begins where its
// session's record says, and a record is a file a session's own commands
// may have written. A pi told the one folder ends with 65 and one line,
// before it loads any extension, where the session it would go on with
// works in another: the folder its record names, or for a start that names
// no session the folder pi was begun in. It does so with or without the
// word that nobody watches, and goes on where the two are one folder as
// the disk names them. Nothing pi starts inherits the word.
//
// Every start here has a pipe for a terminal, so the question pi asks at
// one for a session whose folder is gone, whose answer may move the
// session, is never met; nothing here holds the read made after it.
// The starts are made by the helper beside this file.
// Run as: node THIS PI_ROOT [CLI]
import assert from "node:assert/strict";
import { mkdirSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import {
  forkedNothing,
  ID,
  laid,
  ONLY,
  own,
  probed,
  started,
  swept,
  top,
  WORD,
} from "./pi-windowed-starts.mjs";

const REGEX_OWN = /[.*+?^${}()|[\]\\]/gu;

/** `text` as a pattern that matches it and nothing else. */
const exactly = (text) => text.replace(REGEX_OWN, "\\$&");

/** What pi says after a session's id where it works in `folder`, its start let begin only in `only`. */
const outsideItsOne = (folder, only) =>
  [
    `works in ${folder},`,
    `and this start may begin only in ${only} (${ONLY}):`,
    "it ends here.",
    "Start it again in the first folder, or start a new session in the second.",
  ].join(" ");

/** The whole line, of the session every home here is laid with. */
const ofTheLaid = (folder, only) =>
  new RegExp(`^${exactly(`pi: session 01a26256 ${outsideItsOne(folder, only)}`)}$`, "u");

/**
 * That a pi started with `start`'s words and environment over `at` ended
 * with 65 and one line that matches `expected`, before it loaded an
 * extension, and left the home's records as they were laid.
 */
async function endsOutsideItsOneFolder(at, start, expected, why) {
  const ran = await started(at, start.words, start.env, { closed: true });
  assert.equal(ran.code, 65, `${why}, ends 65:\n${ran.out}\n${ran.err}`);
  assert.match(ran.said.trim(), expected, `${why}: one line, and no question`);
  assert.deepEqual(probed(at), [], `${why}: before it loads any extension`);
  forkedNothing(at, why);
}

try {
  // Told the one folder it may begin in, and that folder is where its
  // session was made: it goes on as it does without the second word, named
  // so outright or by a link the disk follows to it, and nothing pi starts
  // inherits either word.
  {
    const made = join(top, "made-only");
    mkdirSync(made);
    const at = laid("only-same", made);
    const ran = await started(
      at,
      ["--session", ID, "-p", "say nothing"],
      { [WORD]: "1", [ONLY]: made },
      { until: /^pi: /mu },
    );
    assert.equal(ran.ended, false, `it ends by itself:\n${ran.out}\n${ran.err}`);
    assert.equal(own(ran.err).length, 1, `the one line that it begins there:\n${ran.err}`);
    assert.deepEqual(
      probed(at),
      [{ loaded: true }, { id: ID, folder: made, word: null, only: null }],
      `it goes on where it may begin:\n${ran.err}`,
    );
    forkedNothing(at, "begun in its one folder");

    const link = join(top, "link-to-made-only");
    symlinkSync(made, link);
    const linked = { ...laid("only-link", made), cwd: made };
    const through = await started(
      linked,
      ["--session", ID, "-p", "say nothing"],
      { [ONLY]: link },
      { closed: true },
    );
    assert.equal(through.ended, false, `it ends by itself:\n${through.out}\n${through.err}`);
    assert.deepEqual(own(through.err), [], `nothing of its own:\n${through.err}`);
    assert.deepEqual(
      probed(linked),
      [{ loaded: true }, { id: ID, folder: made, word: null, only: null }],
      `a link to its folder names that folder:\n${through.err}`,
    );
  }

  // Told another folder than the one its session works in: it ends with 65
  // and one line that names both and ends on a way, before any extension
  // loads. So it does begun elsewhere with nobody watching, where the
  // first word alone would move it to the record's folder, and begun in
  // the record's own folder with no first word at all.
  {
    const made = join(top, "made-outside");
    const other = join(top, "other-outside");
    mkdirSync(made);
    mkdirSync(other);
    assert.ok(
      `pi: session 01a26256 ${outsideItsOne("", "")}`.length <= 176,
      "under 240 characters with two folders of 32",
    );
    await endsOutsideItsOneFolder(
      laid("outside-told", made),
      { words: ["--session", ID], env: { [WORD]: "1", [ONLY]: other } },
      ofTheLaid(made, other),
      "told nobody watches, and another folder",
    );
    await endsOutsideItsOneFolder(
      { ...laid("outside-untold", made), cwd: made },
      { words: ["--session", ID], env: { [ONLY]: other } },
      ofTheLaid(made, other),
      "begun where its record says, and told another folder",
    );

    // Its record's folder is gone as well: the folder it may not begin in
    // is what it says, since restoring that one would mend nothing.
    const gone = join(top, "gone-outside");
    await endsOutsideItsOneFolder(
      laid("outside-gone", gone),
      { words: ["--session", ID], env: { [WORD]: "1", [ONLY]: other } },
      ofTheLaid(gone, other),
      "its folder gone, and told another",
    );
    // So it says with no first word, opened by its record, ahead of pi's
    // own refusal of a session whose folder is gone.
    const untold = laid("outside-gone-untold", gone);
    await endsOutsideItsOneFolder(
      untold,
      { words: ["--session", untold.record], env: { [ONLY]: other } },
      ofTheLaid(gone, other),
      "its folder gone, told another and not that nobody watches",
    );

    // A word that names no absolute folder lets it begin nowhere: the
    // empty one, and a name that only the folder pi was begun in turns
    // into the session's own.
    await endsOutsideItsOneFolder(
      { ...laid("outside-empty", made), cwd: made },
      { words: ["--session", ID], env: { [ONLY]: "" } },
      ofTheLaid(made, ""),
      "a word that is empty",
    );
    await endsOutsideItsOneFolder(
      { ...laid("outside-relative", made), cwd: top },
      { words: ["--session", ID], env: { [WORD]: "1", [ONLY]: "made-outside" } },
      ofTheLaid(made, "made-outside"),
      "a word that is no absolute path",
    );
  }

  // A start that names no session is held as well: pi works in the folder
  // it was begun in, which is the one named or the start ends, having
  // written no record.
  {
    const made = join(top, "made-new");
    const other = join(top, "other-new");
    mkdirSync(made);
    mkdirSync(other);
    const at = laid("new-outside", made);
    // A new session's id is made as it starts, so the line is held past it.
    const said = exactly(outsideItsOne(at.elsewhere, other));
    await endsOutsideItsOneFolder(
      at,
      { words: ["-p", "say nothing"], env: { [WORD]: "1", [ONLY]: other } },
      new RegExp(`^pi: session [0-9a-f-]{8} ${said}$`, "u"),
      "a new session begun outside its one folder",
    );

    const within = laid("new-within", made);
    const ran = await started(
      within,
      ["-p", "say nothing"],
      { [WORD]: "1", [ONLY]: within.elsewhere },
      { closed: true },
    );
    assert.equal(ran.ended, false, `it ends by itself:\n${ran.out}\n${ran.err}`);
    assert.deepEqual(own(ran.err), [], `nothing of its own:\n${ran.err}`);
    const [loaded, went] = probed(within);
    assert.deepEqual(loaded, { loaded: true }, `it goes on:\n${ran.err}`);
    assert.equal(went.folder, within.elsewhere, "in the folder it was begun in");
    assert.equal(went.only, null, "and nothing it starts inherits the word");
  }
} finally {
  swept();
}
process.stdout.write("pi-windowed-begins-only-where-named: ok\n");
