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
// Run as: node THIS PI_ROOT [CLI]
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";

const root = resolve(process.argv[2]);
const cli = process.argv[3] ? resolve(process.argv[3]) : `${root}/dist/bundle/cli.js`;

const WORD = "PI_STARTS_UNATTENDED";
const QUESTION = "Fork this session into current directory?";
const ID = "01a26256-8ba0-773b-b843-3ec301bbb1f5";
const WHEN = "2026-12-16T05:22:41.000Z";

/** How long a pi gets to say what it says or to end, before the test gives up on it. */
const WITHIN_MS = 60_000;

const top = realpathSync(mkdtempSync(join(tmpdir(), "pi-unattended-")));

/**
 * An extension that says, in the file its environment names, that pi
 * loaded it and then, as the session starts, which session pi went on
 * with, the folder pi works in for it, and whether the launcher's word is
 * still in the environment of what pi starts. What pi says of itself is
 * no proof of any of these.
 */
const probe = join(top, "probe.mjs");
writeFileSync(
  probe,
  [
    'import { appendFileSync } from "node:fs";',
    "const say = (what) =>",
    '  appendFileSync(process.env.PROBE_SAYS, JSON.stringify(what) + "\\n");',
    "say({ loaded: true });",
    "export default function (pi) {",
    '  pi.on("session_start", (_event, ctx) => {',
    "    say({",
    "      id: ctx.sessionManager.getSessionId(),",
    "      folder: ctx.cwd,",
    `      word: process.env.${WORD} ?? null,`,
    "    });",
    "  });",
    "}",
    "",
  ].join("\n"),
);

/** What the probe said in the pi started over `at`: nothing where pi never loaded it. */
function probed(at) {
  if (!existsSync(at.says)) {
    return [];
  }
  return readFileSync(at.says, "utf8")
    .split("\n")
    .filter((line) => line !== "")
    .map((line) => JSON.parse(line));
}

const LEADING_SLASH = /^\//u;
const SLASH_OR_COLON = /[/:]/gu;

/** The folder pi keeps the records of sessions made in `folder` in, under its own layout. */
const ofFolder = (folder) =>
  `--${folder.replace(LEADING_SLASH, "").replace(SLASH_OR_COLON, "-")}--`;

/**
 * A home with one session's record, made in `madeIn`, and a folder to
 * start pi in that is no folder the session was made in. The record lies
 * in a folder pi is named, as a room's launcher names it one, or, where
 * `layout` is pi's own, where pi keeps the records of that folder itself,
 * as a start that names no folder finds them.
 */
function laid(name, madeIn, layout = "named") {
  const home = join(top, "homes", name);
  const kept = layout === "named" ? join(home, "sessions") : join(home, "agent", "sessions");
  const records = layout === "named" ? kept : join(kept, ofFolder(madeIn));
  const elsewhere = join(home, "elsewhere");
  mkdirSync(records, { recursive: true });
  mkdirSync(elsewhere);
  const record = join(records, `2026-12-11T04-03-08-000Z_${ID}.jsonl`);
  const lines = [
    { type: "session", version: 3, id: ID, timestamp: WHEN, cwd: madeIn },
    {
      type: "message",
      id: "m1",
      parentId: null,
      timestamp: WHEN,
      message: { role: "user", content: [{ type: "text", text: "carry on" }], timestamp: 0 },
    },
  ];
  writeFileSync(record, `${lines.map((line) => JSON.stringify(line)).join("\n")}\n`);
  return {
    home,
    kept,
    named: layout === "named" ? records : undefined,
    elsewhere,
    record,
    says: join(home, "probe-says"),
    before: readFileSync(record, "utf8"),
  };
}

/**
 * pi started in `cwd` with `words` and `env` over a home of its own, the
 * probe among its extensions, its terminal a pipe nobody writes to until
 * it says what matches `until`, when `answers` is written and the pipe
 * closed, or closed from the start where `closed` says so: what it said
 * on each stream and on both, how it ended, and whether it had to be
 * ended.
 */
function started(at, words, env, { answers, until, closed } = {}) {
  return new Promise((done) => {
    const kept = at.named ? ["--session-dir", at.named] : [];
    const child = spawn(
      process.execPath,
      // Without node's own warnings, which are no word of pi's.
      ["--no-warnings", cli, ...kept, "--offline", "-e", probe, ...words],
      {
        cwd: at.cwd ?? at.elsewhere,
        env: {
          PATH: process.env.PATH,
          HOME: at.home,
          PI_CODING_AGENT_DIR: join(at.home, "agent"),
          PI_SKIP_VERSION_CHECK: "1",
          PI_TELEMETRY: "0",
          PROBE_SAYS: at.says,
          ...env,
        },
        stdio: ["pipe", "pipe", "pipe"],
      },
    );
    let out = "";
    let err = "";
    let ended = false;
    let answered = false;
    if (closed) {
      child.stdin.end();
    }
    // Once it has said what the case waits for, its terminal answers, or
    // closes: a pi with no terminal reads its prompt from there to the end.
    const said = () => {
      if (answered || until === undefined || !until.test(out + err)) {
        return;
      }
      answered = true;
      child.stdin.end(answers ?? "");
    };
    child.stdout.on("data", (chunk) => {
      out += chunk;
      said();
    });
    child.stderr.on("data", (chunk) => {
      err += chunk;
      said();
    });
    const late = setTimeout(() => {
      ended = true;
      child.kill("SIGKILL");
    }, WITHIN_MS);
    child.on("close", (code, signal) => {
      clearTimeout(late);
      // Off a terminal pi says on stderr what it would say on stdout.
      done({ out, err, said: out + err, code, signal, ended, answered });
    });
  });
}

/** The lines pi's patch says on its own, among what `err` holds. */
const own = (err) => err.split("\n").filter((line) => line.startsWith("pi: "));

/** Every record the home keeps, wherever pi would have put another. */
const records = (at) =>
  readdirSync(at.kept, { recursive: true })
    .filter((name) => name.endsWith(".jsonl"))
    .sort();

/** That the home holds the one record it was laid with, as it was laid. */
function forkedNothing(at, why) {
  assert.deepEqual(records(at), [relative(at.kept, at.record)], `${why}: one record`);
  assert.ok(readFileSync(at.record, "utf8").startsWith(at.before), `${why}: the record as laid`);
}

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
      [{ loaded: true }, { id: ID, folder: made, word: null }],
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
      [{ loaded: true }, { id: ID, folder: made, word: null }],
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
  rmSync(top, { recursive: true, force: true });
}
process.stdout.write("pi-windowed-forks-nothing-unattended: ok\n");
