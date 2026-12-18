// What the test of a windowed pi held at a gate (PI_GO_FD) is made of:
// keyed packages that say when their modules load and their factories
// run, a home to hold a start over, and what a held start must and must
// not have done by the time it ends. The cases are in
// pi-windowed-starts-at-a-go.mjs, which imports this.
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, sep } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import {
  forkedNothing,
  ID,
  laid,
  ONLY,
  probed,
  started,
  top,
  WORD,
} from "./pi-windowed-starts.mjs";

export const GATE = "PI_GO_FD";

/** Where node keeps its compiled code of a program that asks it to, in the temporary folder. */
const NODES_OWN = join("tmp", "node-compile-cache");

/** How each line of a start that began nothing ends, as a pattern. */
export const NOTHING = "nothing begun, nothing written\\.";

/** The one line of a start whose gate said what is no go. */
export const UNREAD = new RegExp(
  `^pi: its gate \\(PI_GO_FD\\) said no go pi can read: ${NOTHING}$`,
  "u",
);

/** How long a held pi is watched for what it must not do, once it has loaded ahead. */
export const WATCHED_MS = 400;

/**
 * How long a held pi gets to load what it loads ahead, before the test
 * gives up on it: less than the helper gives a pi to end, so a load ahead
 * that broke is said to be that.
 */
const WITHIN_MS = 30_000;

/** A package at `folder` that says its state is keyed, its one extension the module `lines` make. */
function keyedPackage(folder, name, lines) {
  mkdirSync(join(folder, "extensions"), { recursive: true });
  writeFileSync(
    join(folder, "package.json"),
    JSON.stringify({
      name,
      type: "module",
      pi: { extensions: ["./extensions"], sessionStateKeyed: true },
    }),
  );
  writeFileSync(join(folder, "extensions", `${name}.js`), [...lines, ""].join("\n"));
}

const SAYS = [
  'import { appendFileSync } from "node:fs";',
  "const say = (what) =>",
  '  appendFileSync(process.env.HELD_SAYS, JSON.stringify(what) + "\\n");',
  "const named = (name) => process.env[name] ?? null;",
];

/**
 * A package that says its state is keyed, with one extension that says,
 * in the file its environment names, the folder pi stood in as its module
 * was evaluated and which of the launcher's words to the start its
 * environment held then and, each time its factory is called, the folder
 * pi stands in then, by the process and by its environment, and whether
 * the gate's name is in the environment.
 */
const keyed = join(top, "keyed");
keyedPackage(keyed, "held", [
  ...SAYS,
  "say({",
  "  loaded: process.cwd(),",
  `  gate: named("${GATE}"),`,
  `  word: named("${WORD}"),`,
  `  only: named("${ONLY}"),`,
  "});",
  "export default function () {",
  `  say({ made: process.cwd(), gate: named("${GATE}"), pwd: named("PWD") });`,
  "}",
]);

/**
 * A keyed package whose module can't be evaluated in the folder its
 * environment names, and can anywhere else: it says where it broke and
 * where it loaded.
 */
export const breaks = join(top, "breaks");
keyedPackage(breaks, "breaks", [
  ...SAYS,
  "if (process.cwd() === process.env.HELD_BREAKS_IN) {",
  "  say({ broke: process.cwd() });",
  '  throw new Error("It breaks where pi was started.");',
  "}",
  "say({ mended: process.cwd() });",
  "export default function () {}",
]);

/** How long the slow package's module takes to be evaluated, which a pi told to end doesn't wait out. */
const SLOW_MS = 3000;

/**
 * A keyed package whose module takes a while to be evaluated, and says
 * as it begins to be and once it has been.
 */
export const slow = join(top, "slow");
keyedPackage(slow, "slow", [
  ...SAYS,
  'say({ slow: "begun" });',
  `await new Promise((done) => setTimeout(done, ${SLOW_MS}));`,
  'say({ slow: "loaded" });',
  "export default function () {}",
]);

/**
 * Every case of `cases` run to its end, side by side, and the first that
 * failed thrown: none is left running over a home the sweep takes away.
 */
export async function every(cases) {
  for (const ended of await Promise.allSettled(cases)) {
    if (ended.status === "rejected") {
      throw ended.reason;
    }
  }
}

/**
 * A home as the helper lays it, with where the keyed extension says what
 * it says and a temporary folder inside the home.
 */
export function laidHeld(name, madeIn) {
  const at = laid(name, madeIn, "pi's own");
  const turned = join(at.home, "tmp");
  mkdirSync(turned);
  return { ...at, heldSays: join(top, `${name}-held-says`), turned };
}

/** What the keyed extensions said in the pi started over `at`. */
export function held(at) {
  if (!existsSync(at.heldSays)) {
    return [];
  }
  return readFileSync(at.heldSays, "utf8")
    .split("\n")
    .filter((line) => line !== "")
    .map((line) => JSON.parse(line));
}

/**
 * What the keyed extension says of a module loaded ahead in the pi
 * started over `at`: in the folder pi was started in, with none of the
 * launcher's words to the start in its environment.
 */
export const ahead = (at) => ({ loaded: at.elsewhere, gate: null, word: null, only: null });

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
export const holds = (at) =>
  readdirSync(at.home, { recursive: true })
    .filter((name) => name !== join("tmp", "jiti"))
    .filter((name) => !`${name}${sep}`.startsWith(`${NODES_OWN}${sep}`))
    .sort();

/** Waits until the keyed extensions have said `count` things in the pi started over `at`. */
export async function loadedAhead(at, count = 1) {
  const until = Date.now() + WITHIN_MS;
  while (held(at).length < count) {
    assert.ok(Date.now() < until, "the held pi loads the keyed extension ahead of its go");
    await later(20);
  }
}

/**
 * pi started over `at`, the keyed package named outright and `others`
 * after it, held until `go` answers its line.
 */
export const heldStart = (at, go, env = {}, others = []) =>
  started(
    at,
    ["-e", keyed, ...others.flatMap((other) => ["-e", other])],
    { HELD_SAYS: at.heldSays, TMPDIR: at.turned, ...env },
    { closed: true, go },
  );

/** The line a launcher says through the gate. */
export const saying = (go) => `${JSON.stringify(go)}\n`;

/** The words that go on with the session `at` was laid with. */
export const goesOn = (at) => [
  "--session-dir",
  dirname(at.record),
  "--session",
  ID,
  "-p",
  "say nothing",
];

/**
 * That a pi held over `at`, its gate answered with `says` once it had
 * loaded ahead, ended with `code`, said on stderr only what matches
 * `expected`, called no factory, loaded no extension of a package that
 * isn't keyed, and left the home as it was laid; `why` names the case.
 */
export async function endsHavingBegunNothing(at, why, { says, code, expected }) {
  const before = holds(at);
  const ran = await heldStart(at, async () => {
    await loadedAhead(at);
    return says;
  });
  assert.equal(ran.code, code, `${why}, ends ${code}:\n${ran.out}\n${ran.err}`);
  assert.match(ran.err.trim(), expected, `${why}: what it says`);
  assert.equal(ran.out, "", `${why}: nothing where its answers go`);
  assert.deepEqual(held(at), [ahead(at)], `${why}: no factory called`);
  assert.deepEqual(probed(at), [], `${why}: nothing of a folder loaded`);
  assert.deepEqual(holds(at), before, `${why}: nothing written`);
  forkedNothing(at, why);
}

/**
 * That pi started over `at` under `env`, with `gate` for its fourth
 * descriptor where one is given, ended with 70 and the one line
 * `expected` matches, having loaded nothing, begun nothing and written
 * nothing; `why` names the case.
 */
export async function endsBeforeItLoads(at, why, { env, gate, expected }) {
  const before = holds(at);
  const ran = await started(
    at,
    ["-e", keyed],
    { HELD_SAYS: at.heldSays, TMPDIR: at.turned, ...env },
    { closed: true, gate },
  );
  assert.equal(ran.code, 70, `${why}, ends 70:\n${ran.out}\n${ran.err}`);
  assert.match(ran.err.trim(), expected, `${why}: what it says`);
  assert.deepEqual(held(at), [], `${why}: no module loaded`);
  assert.deepEqual(probed(at), [], `${why}: nothing of a folder loaded`);
  assert.deepEqual(holds(at), before, `${why}: nothing written`);
  forkedNothing(at, why);
}

/**
 * That a pi held over `at` under `env`, its session made in `made` and
 * its go to another folder, went on with the session in the folder it was
 * made in, as a start nobody watches does where it may: `why` names the
 * case, and `only` is what the go says of its one folder.
 */
export async function goesOnWhereMade(at, why, made, { env, cwd, only }) {
  const ran = await heldStart(at, async () => saying({ cwd, args: goesOn(at), only }), env);
  assert.equal(ran.ended, false, `${why}, ends by itself:\n${ran.out}\n${ran.err}`);
  assert.deepEqual(held(at)[0], ahead(at), `${why}: loaded with none of the launcher's words`);
  assert.deepEqual(
    probed(at),
    [{ loaded: true }, { id: ID, folder: made, word: null, only: null }],
    `${why}: it goes on in the folder the session was made in:\n${ran.err}`,
  );
  forkedNothing(at, why);
}
