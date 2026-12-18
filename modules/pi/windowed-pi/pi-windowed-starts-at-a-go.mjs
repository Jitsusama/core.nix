// pi as a windowed session runs it can be started before its launcher
// knows where the session works, and held at a gate until it does: a pipe
// pi inherits, named by PI_GO_FD. A room's launcher settles a moved
// session's folder and fence in most of a second, and pi spends about as
// long loading a harness whose modules are of no folder, so the two are
// run side by side. Held, pi loads the modules of each extension named
// outright whose package says its state is keyed, calls no factory, opens
// no session and writes nothing; the launcher's one line through the gate
// says the folder the start begins in and its further words, and pi begins
// as a pi started there with those words would, loading nothing twice. A
// gate that closes with no line, as a launcher that died or refused
// closes it, ends pi with 70 and one line, and a line that says how to
// end ends it so with none. Nothing pi starts inherits the gate's name.
//
// Every start here has a pipe for a terminal. The starts are made by the
// helper beside this file.
// Run as: node THIS PI_ROOT [CLI]
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, sep } from "node:path";
import { setTimeout as later } from "node:timers/promises";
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

const GATE = "PI_GO_FD";

/** Where node keeps its compiled code of a program that asks it to, in the temporary folder. */
const NODES_OWN = join("tmp", "node-compile-cache");

/** How each line of a start that began nothing ends, as a pattern. */
const NOTHING = "nothing begun, nothing written\\.";

/** How long a held pi is watched for what it must not do, once it has loaded ahead. */
const WATCHED_MS = 400;

/** How long a held pi gets to load what it loads ahead, before the test gives up on it. */
const WITHIN_MS = 60_000;

/**
 * A package that says its state is keyed, with one extension that says,
 * in the file its environment names, the folder pi stood in as its module
 * was evaluated and, each time its factory is called, the folder pi
 * stands in then and whether the gate's name is still in the environment.
 */
const keyed = join(top, "keyed");
mkdirSync(join(keyed, "extensions"), { recursive: true });
writeFileSync(
  join(keyed, "package.json"),
  JSON.stringify({
    name: "held",
    type: "module",
    pi: { extensions: ["./extensions"], sessionStateKeyed: true },
  }),
);
writeFileSync(
  join(keyed, "extensions", "held.js"),
  [
    'import { appendFileSync } from "node:fs";',
    "const say = (what) =>",
    '  appendFileSync(process.env.HELD_SAYS, JSON.stringify(what) + "\\n");',
    "say({ loaded: process.cwd() });",
    "export default function () {",
    `  say({ made: process.cwd(), gate: process.env.${GATE} ?? null });`,
    "}",
    "",
  ].join("\n"),
);

/**
 * A home as the helper lays it, with where the keyed extension says what
 * it says and a temporary folder inside the home.
 */
function laidHeld(name, madeIn) {
  const at = laid(name, madeIn, "pi's own");
  const turned = join(at.home, "tmp");
  mkdirSync(turned);
  return { ...at, heldSays: join(top, `${name}-held-says`), turned };
}

/** What the keyed extension said in the pi started over `at`. */
function held(at) {
  if (!existsSync(at.heldSays)) {
    return [];
  }
  return readFileSync(at.heldSays, "utf8")
    .split("\n")
    .filter((line) => line !== "")
    .map((line) => JSON.parse(line));
}

/**
 * Every file and folder the home holds, pi's own folder and its temporary
 * one among them, but for the two caches of compiled code kept in the
 * temporary one. pi's loader makes the folder it keeps the modules it
 * turns in as it first loads a module, and a module turned ahead of a go
 * is the one the start would turn: anything kept in that folder is told,
 * and a package that needs no turning keeps nothing. Node keeps its own
 * compiled code of pi's program, which the built program asks of it in its
 * first line, before any of pi's code runs, so no gate can stand ahead of
 * it: that folder is left out whole, as any start fills it.
 */
const holds = (at) =>
  readdirSync(at.home, { recursive: true })
    .filter((name) => name !== join("tmp", "jiti"))
    .filter((name) => !`${name}${sep}`.startsWith(`${NODES_OWN}${sep}`))
    .sort();

/** Waits until the keyed extension's module has been evaluated in the pi started over `at`. */
async function loadedAhead(at) {
  const until = Date.now() + WITHIN_MS;
  while (held(at).length === 0) {
    assert.ok(Date.now() < until, "the held pi loads the keyed extension ahead of its go");
    await later(20);
  }
}

/** pi started over `at`, the keyed package named outright, held until `go` answers its line. */
const heldStart = (at, go, env = {}) =>
  started(
    at,
    ["-e", keyed],
    { HELD_SAYS: at.heldSays, TMPDIR: at.turned, ...env },
    { closed: true, go },
  );

/** The line a launcher says through the gate. */
const saying = (go) => `${JSON.stringify(go)}\n`;

/** The words that go on with the session `at` was laid with. */
const goesOn = (at) => ["--session-dir", dirname(at.record), "--session", ID, "-p", "say nothing"];

/**
 * That a pi held over `at`, its gate answered with `says` once it had
 * loaded ahead, ended with `code`, said on stderr only what matches
 * `expected`, called no factory, loaded no extension of a package that
 * isn't keyed, and left the home as it was laid; `why` names the case.
 */
async function endsHavingBegunNothing(at, why, { says, code, expected }) {
  const before = holds(at);
  const ran = await heldStart(at, async () => {
    await loadedAhead(at);
    return says;
  });
  assert.equal(ran.code, code, `${why}, ends ${code}:\n${ran.out}\n${ran.err}`);
  assert.match(ran.err.trim(), expected, `${why}: what it says`);
  assert.equal(ran.out, "", `${why}: nothing where its answers go`);
  assert.deepEqual(held(at), [{ loaded: at.elsewhere }], `${why}: no factory called`);
  assert.deepEqual(probed(at), [], `${why}: nothing of a folder loaded`);
  assert.deepEqual(holds(at), before, `${why}: nothing written`);
  forkedNothing(at, why);
}

try {
  // Held, it loads the keyed package's module in the folder it was started
  // in and does nothing else, however long the gate stays shut: no factory
  // is called, the extension of no keyed package isn't loaded, and its
  // home is as it was laid. Told to go, it begins in the folder the go
  // names, with the go's words, as the session they name: the module is
  // not loaded again, its factory is called there, the start may begin
  // only there, and nothing pi starts inherits the gate's name.
  {
    const made = join(top, "made-go");
    mkdirSync(made);
    const at = laidHeld("go", made);
    const before = holds(at);
    const ran = await heldStart(at, async () => {
      await loadedAhead(at);
      await later(WATCHED_MS);
      assert.deepEqual(held(at), [{ loaded: at.elsewhere }], "held: no factory called");
      assert.deepEqual(probed(at), [], "held: nothing of a folder loaded");
      assert.deepEqual(holds(at), before, "held: nothing written");
      forkedNothing(at, "held");
      return saying({ cwd: made, args: goesOn(at), only: true });
    });
    assert.equal(ran.ended, false, `it ends by itself:\n${ran.out}\n${ran.err}`);
    assert.deepEqual(own(ran.err), [], `nothing of its own:\n${ran.err}`);
    assert.deepEqual(
      held(at),
      [{ loaded: at.elsewhere }, { made, gate: null }],
      `loaded once, and made where the go begins it:\n${ran.err}`,
    );
    assert.deepEqual(
      probed(at),
      [{ loaded: true }, { id: ID, folder: made, word: null, only: null }],
      `it goes on with the session the go names, in its folder:\n${ran.err}`,
    );
    forkedNothing(at, "begun at its go");
  }

  // A go that says the start may begin only in its folder is held as the
  // launcher's word is: a session that works in another ends the start,
  // where the word that nobody watches alone would move it to the
  // record's folder.
  {
    const made = join(top, "made-only-go");
    const other = join(top, "other-only-go");
    mkdirSync(made);
    mkdirSync(other);
    const at = laidHeld("only-go", made);
    const ran = await heldStart(
      at,
      async () => saying({ cwd: other, args: goesOn(at), only: true }),
      { [WORD]: "1" },
    );
    assert.equal(ran.code, 65, `it ends 65:\n${ran.out}\n${ran.err}`);
    assert.equal(
      own(ran.err).join("\n"),
      [
        `pi: session 01a26256 works in ${made},`,
        `and this start may begin only in ${other} (${ONLY}):`,
        "it ends here.",
        "Start it again in the first folder, or start a new session in the second.",
      ].join(" "),
      "the one line of a start outside its one folder",
    );
    assert.deepEqual(probed(at), [], "before it loads an extension of that folder");
    forkedNothing(at, "a go to another folder than its session's");
  }

  // The gate closes with no line, as it does where its launcher died or
  // was ended: pi ends with 70 and one line, having begun nothing. So it
  // does closed before pi has loaded anything.
  {
    const made = join(top, "made-closed");
    mkdirSync(made);
    await endsHavingBegunNothing(laidHeld("closed", made), "its gate closed with no go", {
      says: "",
      code: 70,
      expected: new RegExp(`^pi: its gate \\(PI_GO_FD\\) closed with no go: ${NOTHING}$`, "u"),
    });
    const atOnce = laidHeld("closed-at-once", made);
    const before = holds(atOnce);
    const ran = await heldStart(atOnce, async () => "");
    assert.equal(ran.code, 70, `closed at once, ends 70:\n${ran.out}\n${ran.err}`);
    assert.equal(own(ran.err).length, 1, `closed at once, one line:\n${ran.err}`);
    assert.deepEqual(probed(atOnce), [], "closed at once: nothing of a folder loaded");
    assert.deepEqual(holds(atOnce), before, "closed at once: nothing written");
  }

  // The launcher refused the start and said why itself: the go says how
  // pi ends, and pi ends so with no word of its own.
  {
    const made = join(top, "made-refused");
    mkdirSync(made);
    await endsHavingBegunNothing(laidHeld("refused", made), "a go that says how to end", {
      says: saying({ ends: 64 }),
      code: 64,
      expected: /^$/u,
    });
  }

  // A go pi can't begin by: a folder that doesn't stand ends the start
  // with 65, the code a room's launcher ends the same case with, its name
  // said on one line; a line that is no go, or names no absolute folder,
  // ends it with 70.
  {
    const made = join(top, "made-unread");
    mkdirSync(made);
    const gone = laidHeld("gone", made);
    await endsHavingBegunNothing(gone, "a go to a folder that doesn't stand", {
      says: saying({ cwd: join(top, "no\nwhere"), args: goesOn(gone) }),
      code: 65,
      expected: new RegExp(
        `^pi: can't enter \\S+no\\?where \\(ENOENT\\), where its go begins it: ${NOTHING}$`,
        "u",
      ),
    });
    const unread = new RegExp(
      `^pi: its gate \\(PI_GO_FD\\) said no go pi can read: ${NOTHING}$`,
      "u",
    );
    await endsHavingBegunNothing(laidHeld("no-go", made), "a line that is no go", {
      says: "go on\n",
      code: 70,
      expected: unread,
    });
    const relative = laidHeld("relative", made);
    await endsHavingBegunNothing(relative, "a go that names no absolute folder", {
      says: saying({ cwd: "made-unread", args: goesOn(relative) }),
      code: 70,
      expected: unread,
    });
  }

  // A gate named that pi doesn't hold, or by no number: it ends with 70
  // and one line, having begun nothing, rather than start ungated.
  {
    const made = join(top, "made-unheld");
    mkdirSync(made);
    for (const [name, named] of [
      ["unheld", "200"],
      ["unnamed", "the gate"],
    ]) {
      const at = laidHeld(name, made);
      const before = holds(at);
      const ran = await heldStart(at, async () => "", { [GATE]: named });
      assert.equal(ran.code, 70, `${name}, ends 70:\n${ran.out}\n${ran.err}`);
      assert.equal(own(ran.err).length, 1, `${name}, one line:\n${ran.err}`);
      assert.deepEqual(probed(at), [], `${name}: nothing of a folder loaded`);
      assert.deepEqual(holds(at), before, `${name}: nothing written`);
    }
  }
} finally {
  swept();
}
process.stdout.write("pi-windowed-starts-at-a-go: ok\n");
