// What he can do to a session from the cell the map opens: which acts a
// cell is offered by how it stands, each with the launcher's word, its key
// and whether it is asked twice; that a paused cell says so; that a cell
// opened as it stood at an earlier moment offers none, since it would act
// now; and how the acts are drawn after the ways out, each a press and no
// link.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { allow } from "../acts.ts";
import { cellsOf } from "../cells.ts";
import { type Opened, openedOf } from "../opened.ts";
import { hung } from "../rows.ts";
import { webOf } from "../web.ts";
import { reading } from "./reading.ts";
import { realm } from "./realm.ts";

/** Every act the sites' server takes for a session, as a feed that names them all lets a page ask. */
const EVERY = ["pause", "resume", "park", "wake", "stop", "close"];
allow(EVERY);

/** The one cell of a small web, opened, a session but for what `more` says. */
function lone(more: Record<string, unknown>): Opened {
  const small = webOf(reading({ cells: [{ name: "SKIFF7", type: "session", ...more }] }));
  assert.ok(small);
  const opened = openedOf(small, "SKIFF7");
  assert.ok(opened);
  return opened;
}

/** Each act of `opened` as its word, its key and whether it is asked twice. */
const offered = (opened: Opened): string[] =>
  opened.acts.map((each) => `${each.words} ${each.key}${each.twice ? " twice" : ""}`);

it("offers a session that runs a pause, a park, a stop and a close, the last two asked twice", () => {
  const opened = lone({ standing: "moving", machine: "kestrel" });
  assert.deepEqual(offered(opened), ["Pause p", "Park z", "Stop x twice", "Close w twice"]);
  assert.deepEqual(
    opened.acts.map((each) => [each.act, each.address]),
    [
      ["pause", "SKIFF7"],
      ["park", "SKIFF7"],
      ["stop", "SKIFF7"],
      ["close", "SKIFF7"],
    ],
    "an act isn't asked by the name the server takes, for the cell's own address",
  );
});

it("offers a paused session a resume by the pause's key, and says it is paused", () => {
  for (const more of [{ standing: "quiet", paused: true }, { standing: "paused" }]) {
    const opened = lone(more);
    assert.deepEqual(offered(opened), ["Resume p", "Park z", "Stop x twice", "Close w twice"]);
    assert.ok(opened.stands.startsWith("paused; "), `it stands as: ${opened.stands}`);
  }
  assert.ok(!lone({ standing: "quiet" }).stands.includes("paused"), "a cell not paused says it is");
});

it("offers a parked session a wake by the park's key and a close, and no pause or stop", () => {
  assert.deepEqual(offered(lone({ standing: "dormant" })), ["Wake z", "Close w twice"]);
});

it("offers nothing to a session out of reach, a receptor or a cell that has ended", () => {
  assert.deepEqual(lone({ standing: "unreachable" }).acts, []);
  assert.deepEqual(lone({ type: "receptor", state: "reading" }).acts, []);
  const web = webOf(realm().now);
  assert.ok(web);
  assert.deepEqual(openedOf(web, "ENDED0")?.acts, []);
});

it("reads a cell as paused by its own word or by how it stands, and a receptor never", () => {
  const read = (record: object) =>
    cellsOf({ cells: [{ name: "A", ...record }] as never, machines: [] })[0]?.paused;
  assert.equal(read({ type: "session", paused: true, standing: "needs-you" }), true);
  assert.equal(read({ type: "session", standing: "paused" }), true);
  assert.equal(read({ type: "session", paused: "yes" }), undefined);
  assert.equal(read({ type: "receptor", paused: true }), undefined);
});

it("draws the acts after the ways out, each a press wearing its key and none a link", () => {
  const drawn = hung(lone({ standing: "moving", machine: "kestrel" }));
  const ways = drawn.slice(drawn.indexOf('<p class="ways">'), drawn.indexOf("</p>") + 4);
  assert.ok(
    ways.indexOf("<i>open in</i>") < ways.indexOf('<span class="acts"><i>or</i>'),
    `the acts don't follow the ways out: ${ways}`,
  );
  assert.ok(
    ways.includes(
      '<button type="button" data-act="pause" data-for="SKIFF7" data-way="p">Pause <kbd>p</kbd></button>',
    ),
    `a pause isn't a press asked once: ${ways}`,
  );
  assert.ok(
    ways.includes(
      '<button type="button" data-act="stop" data-for="SKIFF7" data-twice data-way="x">Stop <kbd>x</kbd></button>',
    ),
    `a stop isn't a press asked twice: ${ways}`,
  );
  assert.equal(ways.match(/<a [^>]*data-act/gu), null, "an act is drawn as a link");
});

it("draws no acts, and no word for them, on a cell offered none", () => {
  const drawn = hung(lone({ standing: "unreachable", machine: "kestrel" }));
  assert.ok(!drawn.includes("acts"), `a cell out of reach is drawn with acts: ${drawn}`);
});

it("offers no act on a cell opened as it stood earlier, since what it is asked it does now", () => {
  const then = webOf({
    ...reading({ cells: [{ name: "SKIFF7", type: "session", standing: "moving" }] }),
    past: true,
  });
  assert.ok(then);
  const opened = openedOf(then, "SKIFF7");
  assert.deepEqual(opened === undefined ? undefined : offered(opened), []);
  assert.ok(opened !== undefined && !hung(opened).includes("acts"), "its acts are drawn");
});

it("offers a cell only what the server lets the page ask, and nothing until it has said", () => {
  const running = { standing: "moving", machine: "kestrel" };
  allow([]);
  assert.deepEqual(offered(lone(running)), [], "an act is offered that the page may not ask");
  allow(["pause", "resume", "wake"]);
  assert.deepEqual(offered(lone(running)), ["Pause p"]);
  assert.deepEqual(offered(lone({ standing: "paused" })), ["Resume p"]);
  assert.deepEqual(offered(lone({ standing: "dormant" })), ["Wake z"]);
  const drawn = hung(lone(running));
  assert.ok(!drawn.includes('data-act="stop"'), `a stop is drawn that would be refused: ${drawn}`);
  allow(EVERY);
});
