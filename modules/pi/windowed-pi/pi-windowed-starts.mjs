// What the tests of how a windowed pi starts share: a home with one
// session's record, pi started over it with a pipe for a terminal, and an
// extension that says what pi went on with. Each test starts pi itself.
// Imported by a test run as: node THE-TEST PI_ROOT [CLI]
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import {
  closeSync,
  constants,
  existsSync,
  mkdirSync,
  mkdtempSync,
  openSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
  writeSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";

/** The folder of pi's package, which its program and its modules lie under. */
export const root = resolve(process.argv[2]);
const cli = process.argv[3] ? resolve(process.argv[3]) : `${root}/dist/bundle/cli.js`;

/** The word a launcher says where nobody watches pi's terminal as it starts. */
export const WORD = "PI_STARTS_UNATTENDED";
/** The word a launcher names the one folder a start may begin in by. */
export const ONLY = "PI_BEGINS_ONLY_IN";
export const QUESTION = "Fork this session into current directory?";
export const ID = "01a26256-8ba0-773b-b843-3ec301bbb1f5";
const WHEN = "2026-12-16T05:22:41.000Z";

/** How long a pi gets to say what it says or to end, before the test gives up on it. */
const WITHIN_MS = 60_000;

/** The folder every home and folder of a test lies in, as the disk names it. */
export const top = realpathSync(mkdtempSync(join(tmpdir(), "pi-unattended-")));

/** Takes away everything the test laid. */
export const swept = () => rmSync(top, { recursive: true, force: true });

/** How many gates the tests have made, so each has a name of its own. */
let gates = 0;

/**
 * A pipe by a name, as a launcher's shell makes one, with both its ends
 * held here: node's own pipes to a child are sockets, which a gate is
 * not. Opened to read and write first, which waits for no reader and
 * holds the writing end; the reading end then opens at once, since a
 * writer stands.
 */
function pipe() {
  gates += 1;
  const named = join(top, `gate-${gates}`);
  execFileSync("mkfifo", [named]);
  const writing = openSync(named, constants.O_RDWR);
  return { writing, reading: openSync(named, constants.O_RDONLY) };
}

/**
 * An extension that says, in the file its environment names, that pi
 * loaded it and then, as the session starts, which session pi went on
 * with, the folder pi works in for it, and whether either of the
 * launcher's words is still in the environment of what pi starts. What pi
 * says of itself is no proof of any of these.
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
    `      only: process.env.${ONLY} ?? null,`,
    "    });",
    "  });",
    "}",
    "",
  ].join("\n"),
);

/** What the probe said in the pi started over `at`: nothing where pi never loaded it. */
export function probed(at) {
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
export function laid(name, madeIn, layout = "named") {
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
 * closed, or closed from the start where `closed` says so; `answers` with
 * nothing to wait for is written at once and the pipe left open, as to a
 * pi that takes its commands from it. Where `go` is given, pi is held at
 * a gate, a pipe it inherits as its fourth descriptor and is named by
 * PI_GO_FD, until what `go` answers is written through it and it is
 * closed; `go` is handed a way to say something through the gate and
 * leave it open, and a case that fails in it fails the start, though pi
 * ended first. Where `gate` is given instead, it is what pi inherits as
 * that descriptor and is named so, with nothing said through it: a
 * descriptor's number, or node's word for a pipe of its own, which is a
 * socket and is closed at once. What it said on each stream and on both,
 * how it ended, and whether it had to be ended.
 */
export function started(at, words, env, { answers, until, closed, go, gate } = {}) {
  return new Promise((done, failed) => {
    const kept = at.named ? ["--session-dir", at.named] : [];
    const piped = go === undefined ? undefined : pipe();
    const fourth = piped?.reading ?? gate;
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
          ...(fourth === undefined ? {} : { PI_GO_FD: "3" }),
          ...env,
        },
        stdio: ["pipe", "pipe", "pipe", ...(fourth === undefined ? [] : [fourth])],
      },
    );
    // What the case did while pi was held, which the start waits for
    // before it answers: a case that failed there fails the start.
    let held = Promise.resolve();
    if (piped !== undefined) {
      // pi holds the reading end now, and it alone.
      closeSync(piped.reading);
      const say = (text) => writeSync(piped.writing, text);
      held = go(say)
        .then((line) => {
          if (line !== "") {
            say(line);
          }
        })
        .finally(() => closeSync(piped.writing));
      held.catch(() => child.kill("SIGKILL"));
    } else if (gate === "pipe") {
      child.stdio[3].on("error", () => {
        // A pi that ended first leaves a gate nobody reads, which is no fault of the test's.
      });
      child.stdio[3].end();
    }
    let out = "";
    let err = "";
    let ended = false;
    let answered = false;
    if (closed) {
      child.stdin.end();
    } else if (until === undefined && answers !== undefined) {
      child.stdin.write(answers);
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
      held.then(() => done({ out, err, said: out + err, code, signal, ended, answered }), failed);
    });
  });
}

/** The lines pi's patch says on its own, among what `err` holds. */
export const own = (err) => err.split("\n").filter((line) => line.startsWith("pi: "));

/** Every record the home keeps, wherever pi would have put another. */
export const records = (at) =>
  readdirSync(at.kept, { recursive: true })
    .filter((name) => name.endsWith(".jsonl"))
    .sort();

/** That the home holds the one record it was laid with, as it was laid. */
export function forkedNothing(at, why) {
  assert.deepEqual(records(at), [relative(at.kept, at.record)], `${why}: one record`);
  assert.ok(readFileSync(at.record, "utf8").startsWith(at.before), `${why}: the record as laid`);
}
