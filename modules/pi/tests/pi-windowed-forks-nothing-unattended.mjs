// pi as a windowed session runs it asks its terminal nothing as it opens a
// session where its launcher says nobody watches (PI_STARTS_UNATTENDED=1).
// Unpatched, pi started by a session's id in another folder than the one
// the session was made in asks «Fork this session into current directory?»
// and reads its terminal for the answer, whoever is there: on 16 December
// a hold's pi, begun again in its hold's folder, sat at that question for
// 32 minutes, deaf, until a hand ended it. Unattended, the patched pi opens
// the same session in the folder its record names, saying so in one line,
// and ends with 65 and one line where that folder can't be entered, as it
// does in place of pi's other question, of a folder that is gone. It forks
// nothing either way, and ends before it loads any extension, so nothing a
// harness writes for its holder, as the word that it parked, is written by
// a pi that ends so. Without the word it asks as before.
// Run as: node THIS PI_ROOT [CLI]
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import {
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
import { join, resolve } from "node:path";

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
 * An extension that leaves a file as pi loads it, at the path its
 * environment names: whether a pi came as far as its extensions.
 */
const probe = join(top, "probe.mjs");
writeFileSync(
  probe,
  [
    'import { writeFileSync } from "node:fs";',
    'writeFileSync(process.env.PROBE_LOADED, "loaded");',
    "export default function () {}",
    "",
  ].join("\n"),
);

/**
 * A home with one session's record in the folder pi is named, as a
 * launcher that names it one keeps them, made in `madeIn`, and a folder to
 * start pi in that is no folder the session was made in.
 */
function laid(name, madeIn) {
  const home = join(top, "homes", name);
  const records = join(home, "sessions");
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
  return { home, records, elsewhere, record, before: readFileSync(record, "utf8") };
}

/**
 * pi started in `cwd` with `words` and `env` over a home of its own, its
 * terminal a pipe nobody writes to until it says what matches `until`,
 * when `answers` is written and the pipe closed, or closed from the start
 * where `closed` says so: what it said on each stream and on both, how
 * it ended, and whether it had to be ended.
 */
function started(at, words, env, { answers, until, closed } = {}) {
  return new Promise((done) => {
    const child = spawn(
      process.execPath,
      [cli, "--session-dir", at.records, "--offline", ...words],
      {
        cwd: at.cwd ?? at.elsewhere,
        env: {
          PATH: process.env.PATH,
          HOME: at.home,
          PI_CODING_AGENT_DIR: join(at.home, "agent"),
          PI_SKIP_VERSION_CHECK: "1",
          PI_TELEMETRY: "0",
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

/** That the home holds the one record it was laid with, as it was laid. */
function forkedNothing(at, why) {
  assert.deepEqual(readdirSync(at.records), [at.record.split("/").at(-1)], `${why}: one record`);
  assert.ok(readFileSync(at.record, "utf8").startsWith(at.before), `${why}: the record as laid`);
}

try {
  // Begun again by its id in its hold's folder, with nobody watching: the
  // same session, in the folder it was made in, said in one line.
  {
    const made = join(top, "made");
    mkdirSync(made);
    const at = laid("begins", made);
    const loaded = join(at.home, "loaded");
    const ran = await started(
      at,
      ["--session", ID, "-e", probe, "-p", "say nothing"],
      { [WORD]: "1", PROBE_LOADED: loaded },
      { until: /^pi: /mu },
    );
    assert.equal(ran.ended, false, `it ends by itself:\n${ran.out}\n${ran.err}`);
    assert.ok(existsSync(loaded), `and goes on to load its extensions:\n${ran.err}`);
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
    forkedNothing(at, "begun where it was made");
  }

  // The folder it was made in is gone: it ends with a code its holder
  // reads and one line that names the folder and ends on a way.
  {
    const gone = join(top, "gone");
    const at = laid("gone", gone);
    const loaded = join(at.home, "loaded");
    const ran = await started(at, ["--session", ID, "-e", probe], {
      [WORD]: "1",
      PROBE_LOADED: loaded,
    });
    assert.equal(ran.code, 65, `ends 65:\n${ran.out}\n${ran.err}`);
    assert.ok(!existsSync(loaded), "before it loads any extension");
    const lines = own(ran.err);
    assert.equal(
      ran.said.trim(),
      [
        `pi: can't enter ${gone} (ENOENT), where session 01a26256 was made,`,
        `and nobody is here to ask (${WORD}=1): nothing forked.`,
        "Restore it, then start again.",
      ].join(" "),
      "one line, and no question",
    );
    assert.ok(lines[0].length - gone.length <= 160, "under 240 characters with a folder of 80");
    forkedNothing(at, "its folder gone");
  }

  // A file stands where the folder was: no folder to begin in either.
  {
    const file = join(top, "a-file");
    writeFileSync(file, "");
    const at = laid("file", file);
    const ran = await started(at, ["--session", ID], { [WORD]: "1" });
    assert.equal(ran.code, 65, `ends 65:\n${ran.out}\n${ran.err}`);
    assert.match(
      ran.err,
      /^pi: can't enter \S+a-file \(ENOTDIR\), where session 01a26256 was made/u,
    );
    forkedNothing(at, "a file in its folder's place");
  }

  // pi's other question, of a session opened by its record whose folder is
  // gone, is asked of a terminal too: unattended it ends the same way.
  {
    const gone = join(top, "gone-too");
    const at = laid("named", gone);
    const ran = await started(at, ["--session", at.record], { [WORD]: "1" });
    assert.equal(ran.code, 65, `ends 65:\n${ran.out}\n${ran.err}`);
    assert.match(ran.err, /^pi: can't enter \S+gone-too \(ENOENT\)/u);
    assert.ok(!ran.said.includes("does not exist"), "in place of pi's own words for it");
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
    assert.notEqual(ran.code, 65);
    forkedNothing(at, "started where it was made");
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
