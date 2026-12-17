// pi as a windowed session runs it asks its terminal neither of two things
// as it opens a session where its launcher says nobody watches
// (PI_STARTS_UNATTENDED=1). Unpatched, pi started by a session's id in
// another folder than the one the session was made in asks «Fork this
// session into current directory?» and reads its terminal for the answer,
// whoever is there: on 16 December a hold's pi, begun again in its hold's
// folder, sat at that question for 32 minutes, deaf, until a hand ended it.
// Unattended, the patched pi opens the same session in the folder its
// record names, saying so in one line, and ends with 65 and one line where
// that folder can't be entered, in place of what pi does for a session
// whose folder is gone: a choice asked at a terminal, and its own refusal
// off one. It forks nothing unasked, and ends before it loads any
// extension, so nothing a harness writes for its holder, as the word that
// it parked, is written by a pi that ends so. Without the word it asks as
// before.
//
// Every start here has a pipe for a terminal, so pi's choice at a terminal
// is never met; the patch ends the start before pi tells the two apart.
// The starts are made by the helper beside this file.
// Run as: node THIS PI_ROOT [CLI]
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
  forkedNothing,
  ID,
  laid,
  own,
  probed,
  QUESTION,
  records,
  started,
  swept,
  top,
  WORD,
} from "./pi-windowed-starts.mjs";

/** The line a pi that can't enter `folder`, for `code`, ends with, and the way it ends on. */
const cannotEnter = (folder, code, way) =>
  [
    `pi: can't enter ${folder} (${code}), where session 01a26256 was made,`,
    `and nobody is here to ask (${WORD}=1): nothing forked.`,
    `${way}, then start again.`,
  ].join(" ");

/**
 * That an unattended pi started by the session's id, over a record made
 * in `folder`, ended with 65 and the one line `expected`, before it
 * loaded an extension, and forked nothing.
 */
async function endsWithoutItsFolder(at, expected, why) {
  const ran = await started(at, ["--session", ID], { [WORD]: "1" });
  assert.equal(ran.code, 65, `${why}, ends 65:\n${ran.out}\n${ran.err}`);
  assert.equal(ran.said.trim(), expected, `${why}: one line, and no question`);
  assert.deepEqual(probed(at), [], `${why}: before it loads any extension`);
  forkedNothing(at, why);
}

try {
  // Begun again by its id in its hold's folder, with nobody watching: the
  // same session, in the folder it was made in, said in one line. So it is
  // where a launcher names pi the folder its records lie in, and where pi
  // finds them in its own.
  for (const layout of ["named", "own"]) {
    const made = join(top, `made-${layout}`);
    mkdirSync(made);
    const at = laid(`begins-${layout}`, made, layout);
    const ran = await started(
      at,
      ["--session", ID, "-p", "say nothing"],
      { [WORD]: "1" },
      { until: /^pi: /mu },
    );
    assert.equal(ran.ended, false, `it ends by itself:\n${ran.out}\n${ran.err}`);
    assert.ok(!ran.said.includes(QUESTION), "it asks nothing");
    const lines = own(ran.err);
    assert.equal(lines.length, 1, `one line of its own:\n${ran.err}`);
    assert.equal(
      lines[0],
      [
        `pi: session 01a26256 was made in ${made}, not ${at.elsewhere},`,
        `and nobody is here to ask (${WORD}=1):`,
        "it begins there as the same session, forking nothing.",
      ].join(" "),
    );
    // The session pi went on with, and the folder it works in for it, as
    // an extension is told them; and the word is of this start alone, so
    // nothing pi starts inherits it.
    assert.deepEqual(
      probed(at),
      [{ loaded: true }, { id: ID, folder: made, word: null, only: null }],
      `it goes on as the same session, where it was made:\n${ran.err}`,
    );
    forkedNothing(at, `begun where it was made (${layout})`);
  }

  // The folder it was made in is gone: it ends with a code its holder
  // reads and one line that names the folder and ends on a way.
  {
    const gone = join(top, "gone");
    const line = cannotEnter(gone, "ENOENT", "Restore it");
    assert.ok(line.length - gone.length <= 160, "under 240 characters with a folder of 80");
    await endsWithoutItsFolder(laid("gone", gone), line, "its folder gone");
    await endsWithoutItsFolder(laid("gone-own", gone, "own"), line, "gone, in pi's own layout");
  }

  // A file stands where the folder was: no folder to begin in either.
  {
    const file = join(top, "a-file");
    writeFileSync(file, "");
    await endsWithoutItsFolder(
      laid("file", file),
      cannotEnter(file, "ENOTDIR", "Restore it"),
      "a file in its folder's place",
    );
  }

  // The folder stands and this account can't enter it, as the incident's
  // was until a hand opened it: mended, not restored. An account that
  // enters every folder, as root does, has no such folder to try.
  if (process.getuid() !== 0) {
    const shut = join(top, "shut");
    mkdirSync(shut);
    chmodSync(shut, 0o600);
    try {
      await endsWithoutItsFolder(
        laid("shut", shut),
        cannotEnter(shut, "EACCES", "Mend it"),
        "a folder it can't enter",
      );
    } finally {
      chmodSync(shut, 0o700);
    }
  }

  // A record names its folder in any characters: the line stays one line.
  {
    const broken = join(top, "bro\nken");
    await endsWithoutItsFolder(
      laid("broken", broken),
      cannotEnter(join(top, "bro?ken"), "ENOENT", "Restore it"),
      "a folder named over two lines",
    );
  }

  // A session opened by its record, whose folder is gone: pi asks at a
  // terminal where to go on, and off one ends with words and a code of
  // its own. Unattended it ends as above in place of either.
  {
    const gone = join(top, "gone-too");
    const at = laid("named", gone);
    const ran = await started(at, ["--session", at.record], { [WORD]: "1" });
    assert.equal(ran.code, 65, `ends 65:\n${ran.out}\n${ran.err}`);
    assert.equal(ran.said.trim(), cannotEnter(gone, "ENOENT", "Restore it"));
    assert.deepEqual(probed(at), [], "before it loads any extension");
    forkedNothing(at, "opened by its record");
  }

  // Started where it was made, it opens as any session does and says
  // nothing of its own.
  {
    const made = join(top, "made-here");
    mkdirSync(made);
    const at = { ...laid("here", made), cwd: made };
    const ran = await started(
      at,
      ["--session", ID, "-p", "say nothing"],
      { [WORD]: "1" },
      { closed: true },
    );
    assert.equal(ran.ended, false, `it ends by itself:\n${ran.out}\n${ran.err}`);
    assert.deepEqual(own(ran.err), [], `nothing of its own:\n${ran.err}`);
    assert.deepEqual(
      probed(at),
      [{ loaded: true }, { id: ID, folder: made, word: null, only: null }],
      `it opens the session:\n${ran.err}`,
    );
    forkedNothing(at, "started where it was made");
  }

  // A fork the start's own words ask for is made as before, also of a
  // session whose folder is gone: a new session, in the folder pi was
  // started in, and the one it was made from left as it was.
  {
    const at = laid("forked", join(top, "gone-forked"));
    const ran = await started(
      at,
      ["--fork", ID, "-p", "say nothing"],
      { [WORD]: "1" },
      { closed: true },
    );
    assert.equal(ran.ended, false, `it ends by itself:\n${ran.out}\n${ran.err}`);
    assert.deepEqual(own(ran.err), [], `nothing of its own:\n${ran.err}`);
    assert.notEqual(ran.code, 65);
    const [loaded, went] = probed(at);
    assert.deepEqual(loaded, { loaded: true }, `it goes on:\n${ran.err}`);
    assert.notEqual(went.id, ID, "as a session of its own");
    assert.equal(went.folder, at.elsewhere, "in the folder it was started in");
    assert.equal(records(at).length, 2, "the fork's record beside the one it was made from");
    assert.ok(readFileSync(at.record, "utf8").startsWith(at.before), "which is as it was laid");
  }

  // Without the word, or with another value, a person may be there: pi
  // asks as it always did, and a no ends it having forked nothing.
  for (const env of [{}, { [WORD]: "0" }]) {
    const made = join(top, `made-asked-${Object.keys(env).length}`);
    mkdirSync(made);
    const at = laid(`asked-${Object.keys(env).length}`, made);
    const ran = await started(at, ["--session", ID], env, { until: /\[y\/N\]/u, answers: "n\n" });
    assert.ok(ran.said.includes(QUESTION), `it asks:\n${ran.said}`);
    assert.equal(ran.answered, true, "and waits for the answer");
    assert.equal(ran.code, 0, "a no ends it as pi ends it");
    assert.deepEqual(own(ran.err), []);
    forkedNothing(at, "asked, and told no");
  }
} finally {
  swept();
}
process.stdout.write("pi-windowed-forks-nothing-unattended: ok\n");
