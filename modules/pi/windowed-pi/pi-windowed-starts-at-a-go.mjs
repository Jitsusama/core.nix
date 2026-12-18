// pi as a windowed session runs it can be started before its launcher
// knows where the session works, and held at a gate until it does: a pipe
// pi inherits, named by PI_GO_FD. A room's launcher settles a moved
// session's folder and fence in most of a second, and pi spends about as
// long loading a harness whose modules are of no folder, so the two are
// run side by side. Held, pi loads the modules of each extension named
// outright whose package says its state is keyed, calls no factory, opens
// no session and writes nothing; the launcher's one line through the gate
// says the folder the start begins in, its further words and whether it
// may begin nowhere else, and pi begins as a pi started there with those
// words would, loading nothing twice. A gate that closes with no line, as
// a launcher that died or refused closes it, ends pi with 70 and one
// line, so does anything said that is no go, and a line that says how to
// end ends it so with none. Nothing pi loads or starts sees the gate's
// name, and nothing it loads ahead sees the launcher's other words.
//
// Every start here has a pipe for a terminal, and every gate is a pipe
// by a name, as a shell makes one. The starts are made by the two helpers
// beside this file.
// Run as: node THIS PI_ROOT [CLI]
import assert from "node:assert/strict";
import { closeSync, existsSync, mkdirSync, openSync, symlinkSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import {
  ahead,
  breaks,
  endsBeforeItLoads,
  endsHavingBegunNothing,
  every,
  GATE,
  goesOn,
  goesOnWhereMade,
  held,
  heldStart,
  holds,
  laidHeld,
  loadedAhead,
  NOTHING,
  saying,
  slow,
  UNREAD,
  WATCHED_MS,
} from "./pi-windowed-held.mjs";
import {
  forkedNothing,
  ID,
  ONLY,
  own,
  probed,
  root,
  swept,
  top,
  WORD,
} from "./pi-windowed-starts.mjs";

/** What a start says that ends with no word of its own. */
const SILENT = /^$/u;

try {
  // The file a launcher looks for before it holds a start, since a pi
  // without it would begin at once.
  assert.ok(
    existsSync(join(root, "dist", "core", "starts-at-a-go.js")),
    "pi's package holds the file a launcher's guard looks for",
  );

  // Held, it loads the keyed package's module in the folder it was started
  // in and does nothing else, however long the gate stays shut: no factory
  // is called, the extension of no keyed package isn't loaded, and its
  // home is as it was laid. So it stays with its go said and the gate
  // still open, since a second holder may yet say more. Told to go, it
  // begins in the folder the go names, with the go's words, as the
  // session they name: the module is not loaded again, its factory is
  // called there, the start may begin only there, and nothing pi starts
  // inherits the gate's name.
  {
    const made = join(top, "made-go");
    mkdirSync(made);
    const at = laidHeld("go", made);
    const before = holds(at);
    const ran = await heldStart(at, async (say) => {
      await loadedAhead(at);
      await later(WATCHED_MS);
      assert.deepEqual(held(at), [ahead(at)], "held: no factory called");
      assert.deepEqual(probed(at), [], "held: nothing of a folder loaded");
      assert.deepEqual(holds(at), before, "held: nothing written");
      forkedNothing(at, "held");
      say(saying({ cwd: made, args: goesOn(at), only: true }));
      await later(WATCHED_MS);
      assert.deepEqual(held(at), [ahead(at)], "its go said, its gate open: no factory called");
      assert.deepEqual(probed(at), [], "its go said, its gate open: nothing of a folder loaded");
      return "";
    });
    assert.equal(ran.ended, false, `it ends by itself:\n${ran.out}\n${ran.err}`);
    assert.deepEqual(own(ran.err), [], `nothing of its own:\n${ran.err}`);
    assert.deepEqual(
      held(at),
      [ahead(at), { made, gate: null, pwd: made }],
      `loaded once, and made where the go begins it:\n${ran.err}`,
    );
    assert.deepEqual(
      probed(at),
      [{ loaded: true }, { id: ID, folder: made, word: null, only: null }],
      `it goes on with the session the go names, in its folder:\n${ran.err}`,
    );
    forkedNothing(at, "begun at its go");
  }

  // A keyed module that can't be loaded while pi is held is left to the
  // start, which loads it again where the go begins it: the start is not
  // ended for it, and the gate is not blamed.
  {
    const made = join(top, "made-breaks");
    mkdirSync(made);
    const at = laidHeld("breaks", made);
    const ran = await heldStart(
      at,
      async () => {
        await loadedAhead(at, 2);
        return saying({ cwd: made, args: goesOn(at), only: true });
      },
      { HELD_BREAKS_IN: at.elsewhere },
      [breaks],
    );
    assert.equal(ran.ended, false, `it ends by itself:\n${ran.out}\n${ran.err}`);
    assert.deepEqual(own(ran.err), [], `nothing of its own:\n${ran.err}`);
    // The loader may try a module that broke more than once.
    const broke = held(at).filter((said) => "broke" in said);
    assert.ok(broke.length > 0, "it broke while pi was held");
    assert.deepEqual(
      held(at).filter((said) => !("broke" in said)),
      [ahead(at), { made, gate: null, pwd: made }, { mended: made }],
      `broken only while held, and loaded again by the start:\n${ran.err}`,
    );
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

    // A go that says it may begin elsewhere holds it to none, and the
    // launcher's own word for the one folder stands over a go's: each
    // start goes on where its session was made. Neither word is in the
    // environment of a module loaded ahead, and both still hold after.
    await every([
      goesOnWhereMade(laidHeld("only-not", made), "a go that holds it to no folder", made, {
        env: { [WORD]: "1" },
        cwd: other,
        only: false,
      }),
      goesOnWhereMade(laidHeld("only-said", made), "a go beside the launcher's word", made, {
        env: { [WORD]: "1", [ONLY]: made },
        cwd: other,
        only: true,
      }),
    ]);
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
    assert.ok(!held(atOnce).some((said) => "made" in said), "closed at once: no factory called");
    assert.deepEqual(probed(atOnce), [], "closed at once: nothing of a folder loaded");
    assert.deepEqual(holds(atOnce), before, "closed at once: nothing written");
  }

  // The launcher refused the start and said why itself: the go says how
  // pi ends, and pi ends so with no word of its own, with the code that
  // reads as well among them.
  {
    const made = join(top, "made-refused");
    mkdirSync(made);
    await every(
      [64, 0].map((code) =>
        endsHavingBegunNothing(laidHeld(`refused-${code}`, made), `a go that says to end ${code}`, {
          says: saying({ ends: code }),
          code,
          expected: SILENT,
        }),
      ),
    );
  }

  // A gate that says no is heard as it closes, whatever pi is still
  // loading: a launcher that refused gets its own code back without
  // waiting out a module slow to load.
  {
    const made = join(top, "made-slow");
    mkdirSync(made);
    const at = laidHeld("slow", made);
    const ran = await heldStart(
      at,
      async () => {
        await loadedAhead(at, 2);
        return saying({ ends: 64 });
      },
      {},
      [slow],
    );
    assert.equal(ran.code, 64, `told to end while it loads, ends 64:\n${ran.out}\n${ran.err}`);
    assert.deepEqual(
      held(at),
      [ahead(at), { slow: "begun" }],
      "it ends before the module has loaded",
    );
  }

  // A go pi can't begin by: a folder that doesn't stand ends the start
  // with 65, the code a room's launcher ends the same case with, its name
  // said on one line, and so does a folder named through a link, which is
  // no name its launcher judged. Anything else the gate says that is no go ends it
  // with 70: a line that is none, a folder that isn't absolute, a key
  // left out, mistyped or unknown, words that aren't words, a refusal pi
  // can't end with or one said beside a folder, a second line, and more
  // than a line could hold.
  {
    const made = join(top, "made-unread");
    mkdirSync(made);
    const gone = laidHeld("gone", made);
    await endsHavingBegunNothing(gone, "a go to a folder that doesn't stand", {
      says: saying({ cwd: join(top, "no\nwhere"), args: goesOn(gone), only: true }),
      code: 65,
      expected: new RegExp(
        `^pi: can't enter \\S+no\\?where \\(ENOENT\\), where its go begins it: ${NOTHING}$`,
        "u",
      ),
    });
    const linked = join(top, "linked-unread");
    symlinkSync(made, linked);
    const byLink = laidHeld("by-link", made);
    await endsHavingBegunNothing(byLink, "a go to a folder by a link", {
      says: saying({ cwd: linked, args: goesOn(byLink), only: true }),
      code: 65,
      expected: new RegExp(
        `^pi: can't begin in \\S+linked-unread, where its go begins it, which is \\S+made-unread by its own name: ${NOTHING}$`,
        "u",
      ),
    });
    const whole = (at) => ({ cwd: made, args: goesOn(at), only: true });
    const unread = (name, why, saysOf) => {
      const at = laidHeld(name, made);
      return endsHavingBegunNothing(at, why, { says: saysOf(at), code: 70, expected: UNREAD });
    };
    const without = (at, key) => {
      const { [key]: _left, ...rest } = whole(at);
      return rest;
    };
    await every([
      unread("no-go", "a line that is no go", () => "go on\n"),
      unread("relative", "a go that names no absolute folder", (at) =>
        saying({ ...whole(at), cwd: "made-unread" }),
      ),
      unread("only-unsaid", "a go that doesn't say whether it is held to its folder", (at) =>
        saying(without(at, "only")),
      ),
      unread("only-mistyped", "a go that says so in other than true or false", (at) =>
        saying({ ...whole(at), only: "true" }),
      ),
      unread("unknown", "a go with a key pi doesn't know", (at) =>
        saying({ ...whole(at), fence: "strict" }),
      ),
      unread("wordless", "a go with no words", (at) => saying(without(at, "args"))),
      unread("unlisted", "a go whose words are no list", (at) =>
        saying({ ...whole(at), args: "--session" }),
      ),
      unread("unworded", "a go with a word that is none", (at) =>
        saying({ ...whole(at), args: [...goesOn(at), 1] }),
      ),
    ]);
    await every([
      ...[256, -1, 1.5, "65"].map((ends, row) =>
        unread(
          `ends-${row}`,
          `a refusal with ${JSON.stringify(ends)}, which pi can't end with`,
          () => saying({ ends }),
        ),
      ),
      unread("ends-beside", "a refusal said beside a folder", (at) =>
        saying({ ...whole(at), ends: 65 }),
      ),
      unread("two-lines", "a go and a second line", (at) => saying(whole(at)).repeat(2)),
      unread(
        "too-much",
        "more than a line could hold",
        (at) => `${" ".repeat(70_000)}${saying(whole(at))}`,
      ),
    ]);
  }

  // A gate named that is no pipe pi could be held at: no number, the
  // terminal's own descriptor, one pi doesn't hold, a socket and a file.
  // Each ends it with 70 and one line before it loads a module, rather
  // than start ungated or read a go from what a session could write.
  {
    const made = join(top, "made-unheld");
    mkdirSync(made);
    const unnamed =
      /^pi: PI_GO_FD names no descriptor a launcher could hold a gate on: nothing begun\.$/u;
    const noPipe = /^pi: PI_GO_FD names descriptor 3, which is no pipe: nothing begun\.$/u;
    const file = laidHeld("file", made);
    const record = openSync(file.record, "r");
    try {
      await every([
        endsBeforeItLoads(laidHeld("unnamed", made), "a gate named by no number", {
          env: { [GATE]: "the gate" },
          expected: unnamed,
        }),
        endsBeforeItLoads(laidHeld("terminal", made), "a gate named as its terminal", {
          env: { [GATE]: "0" },
          expected: unnamed,
        }),
        endsBeforeItLoads(laidHeld("unheld", made), "a gate pi doesn't hold", {
          env: { [GATE]: "200" },
          expected: new RegExp(
            `^pi: its gate \\(PI_GO_FD\\) can't be read \\(EBADF\\): ${NOTHING}$`,
            "u",
          ),
        }),
        endsBeforeItLoads(laidHeld("socket", made), "a gate that is a socket", {
          gate: "pipe",
          expected: noPipe,
        }),
        endsBeforeItLoads(file, "a gate that is a file", { gate: record, expected: noPipe }),
      ]);
    } finally {
      closeSync(record);
    }
  }
} finally {
  swept();
}
process.stdout.write("pi-windowed-starts-at-a-go: ok\n");
