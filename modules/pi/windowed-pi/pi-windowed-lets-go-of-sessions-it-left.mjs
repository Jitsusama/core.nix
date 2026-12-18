// pi as a windowed session runs it lets go of a session it switched away
// from in its own process, though it is the session pi started on and
// though work still running keeps what that session's extension was
// given, as a background command keeps its call's context and its
// extension's bus. Unpatched, main's waiting frame kept the first session
// for pi's life, and the stale context, API and bus each threw on use yet
// kept the session through what was bound for it: on a log of 20 MB with
// the harness loaded, the first log stayed held after four switches.
//
// pi starts interactively on a terminal of its own, a pty python makes,
// as a windowed session runs it. An extension keeps the first session's
// context, API and bus on the process, as running work would, notes the
// first session's manager by a weak reference, switches to a second log
// by a command pi is started with, and once the second session has
// started collects the heap and says whether the first manager is still
// held and whether the context it kept still throws.
// Run as: node THIS PI_ROOT
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const root = resolve(process.argv[2]);
const cli = `${root}/dist/bundle/cli.js`;

/** How long pi gets to start, switch and say what it holds. */
const WITHIN_MS = 60_000;
/** What a terminal answers pi's ask of where its cursor stands. */
const CURSOR_ASKED = "\x1b[6n";
const CURSOR_AT = "\x1b[1;1R";

const top = realpathSync(mkdtempSync(join(tmpdir(), "pi-sessions-it-left-")));
const home = join(top, "home");
const work = join(top, "work");
const sessions = join(top, "sessions");
for (const folder of [join(home, "agent"), work, sessions]) {
  mkdirSync(folder, { recursive: true });
}

const WHEN = "2026-12-18T00:00:00.000Z";
/** A log of one message, made in the folder pi works in. */
function logged(name, id) {
  const file = join(sessions, `${name}.jsonl`);
  const lines = [
    { type: "session", version: 3, id, timestamp: WHEN, cwd: work },
    {
      type: "message",
      id: "m1",
      parentId: null,
      timestamp: WHEN,
      message: { role: "user", content: [{ type: "text", text: name }], timestamp: 0 },
    },
  ];
  writeFileSync(file, `${lines.map((line) => JSON.stringify(line)).join("\n")}\n`);
  return file;
}
const FIRST = "01a26256-8ba0-773b-b843-3ec301bbb1f5";
const SECOND = "01a26256-8ba0-773b-b843-3ec301bbb1f6";
const first = logged("first", FIRST);
const second = logged("second", SECOND);

/**
 * An extension that says, in the file its environment names, which
 * session started first and, once a second has started and the heap has
 * been collected, whether the first's manager is still held and whether
 * the first's context still throws when read. It keeps the first context,
 * API and bus, and the first manager by a weak reference, on the process,
 * as work still running keeps them whichever module started it.
 */
const says = join(top, "says");
const probe = join(top, "probe.mjs");
writeFileSync(
  probe,
  [
    'import { appendFileSync } from "node:fs";',
    "const say = (what) =>",
    '  appendFileSync(process.env.PROBE_SAYS, JSON.stringify(what) + "\\n");',
    "const settle = () => new Promise((done) => setTimeout(done, 20));",
    "export default function (pi) {",
    '  pi.registerCommand("switch-to", {',
    '    description: "switch to the log named",',
    "    handler: async (args, ctx) => {",
    "      await ctx.switchSession(args.trim());",
    "    },",
    "  });",
    '  pi.on("session_start", (_event, ctx) => {',
    "    const id = ctx.sessionManager.getSessionId();",
    "    if (globalThis.firstManager === undefined) {",
    "      globalThis.firstManager = new WeakRef(ctx.sessionManager);",
    "      globalThis.keptByWork = { ctx, pi, bus: pi.events };",
    "      say({ started: id });",
    "      return;",
    "    }",
    "    // Once the switch has returned, so nothing of it is on the stack.",
    "    setTimeout(async () => {",
    "      for (let i = 0; i < 10; i++) {",
    "        gc();",
    "        await settle();",
    "      }",
    "      let staleThrows = false;",
    "      try {",
    "        globalThis.keptByWork.ctx.sessionManager;",
    "      } catch {",
    "        staleThrows = true;",
    "      }",
    "      say({",
    "        switched: id,",
    "        firstHeld: globalThis.firstManager.deref() !== undefined,",
    "        staleThrows,",
    "      });",
    "    }, 200);",
    "  });",
    "}",
    "",
  ].join("\n"),
);

/** What the probe has said so far. */
function probed() {
  if (!existsSync(says)) {
    return [];
  }
  return readFileSync(says, "utf8")
    .split("\n")
    .filter((line) => line !== "")
    .map((line) => JSON.parse(line));
}

// python's pty hands what pi draws to its stdout and what is written to
// its stdin to pi's terminal; nobody types, and the switch is the prompt
// pi starts with.
const child = spawn(
  "python3",
  [
    "-c",
    "import pty, sys; pty.spawn(sys.argv[1:])",
    process.execPath,
    "--no-warnings",
    "--expose-gc",
    cli,
    "--offline",
    "--session-dir",
    sessions,
    "--session",
    first,
    "-e",
    probe,
    `/switch-to ${second}`,
  ],
  {
    cwd: work,
    env: {
      PATH: process.env.PATH,
      HOME: home,
      PI_CODING_AGENT_DIR: join(home, "agent"),
      PI_SKIP_VERSION_CHECK: "1",
      PI_TELEMETRY: "0",
      PROBE_SAYS: says,
      TERM: "xterm-256color",
    },
    stdio: ["pipe", "pipe", "pipe"],
  },
);
let drawn = "";
let err = "";
child.stdout.on("data", (chunk) => {
  drawn += chunk;
  if (String(chunk).includes(CURSOR_ASKED)) {
    child.stdin.write(CURSOR_AT);
  }
});
child.stderr.on("data", (chunk) => {
  err += chunk;
});

/** What the probe said once `enough` holds of it, failing at the limit. */
async function until(enough, what) {
  const end = Date.now() + WITHIN_MS;
  while (Date.now() < end) {
    const said = probed();
    if (enough(said)) {
      return said;
    }
    await new Promise((done) => setTimeout(done, 50));
  }
  throw new Error(`${what}:\n${err}\n${drawn.slice(-4000)}`);
}

try {
  const said = await until((lines) => lines.length >= 2, "pi never switched to the second log");
  assert.deepEqual(said[0], { started: FIRST }, "pi started on another session than the first");
  assert.equal(said[1].switched, SECOND, "pi switched to another session than the second");
  assert.equal(said[1].staleThrows, true, "the context kept from the first session still worked");
  assert.equal(
    said[1].firstHeld,
    false,
    "pi holds the session it switched away from through the context work kept",
  );
} finally {
  child.kill("SIGKILL");
  rmSync(top, { recursive: true, force: true });
}
