// What the map reads of his talks with a session, as the agents daemon
// tells them (its `talks` kind), and what it does with a line he types:
// the newest thing he said to each session and how it stands, in Talk's
// own words, or what the session said back; a cell that opens to it before
// its looks and what it keeps; a Talk offered first to a session a steer
// reaches, but one that asks him; and his words asked of the node's feed
// as a talk, with what became of them said at the foot.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { Hands } from "../../../local-sites/kit/tests/hands.ts";
import { StandIn } from "../../../local-sites/kit/tests/stand-in.ts";
import { Held } from "../../../local-sites/kit/records.ts";
import { sayTo } from "../acting.ts";
import { allow } from "../acts.ts";
import { openedOf } from "../opened.ts";
import { talksOf } from "../talks.ts";
import { webOf } from "../web.ts";
import { reading } from "./reading.ts";

/** A talk as the agents daemon says one, `more` over its fields. */
function talk(at: string, more: Record<string, unknown> = {}) {
  return { id: `talk-${at}`, at, words: "Is the seam mended?", stage: "delivered", ...more };
}

/** A watch told the talks with TERN01 whole. */
function told(talks: readonly unknown[], address = "TERN01"): Held {
  const held = new Held();
  held.took({ records: [{ key: `talks:agents:${address}`, kind: "talks", address, talks }] });
  return held;
}

/** How the one talk told stands. */
const stands = (more: Record<string, unknown>): string | undefined =>
  talksOf(told([talk("2026-12-12T00:02:00Z", more)]))[0]?.stands;

it("reads the newest thing he said to a session, whatever order the daemon tells them in", () => {
  const read = talksOf(
    told([
      talk("2026-12-12T00:02:00Z", { words: "An older one, still open" }),
      talk("2026-12-12T00:09:00Z", { words: "The newest", stage: "replied", reply: "It is." }),
      talk("2026-12-12T00:05:00Z", { words: "Between the two" }),
    ]),
  );
  assert.deepEqual(read, [{ address: "TERN01", words: "The newest", stands: "It is." }]);
});

it("says how a talk stands in Talk's own words until the session says something back", () => {
  assert.equal(stands({ stage: "sent" }), "Sent");
  assert.equal(stands({ stage: "delivered" }), "Delivered");
  assert.equal(stands({ stage: "reading", after: "its turn" }), "Reading");
  assert.equal(stands({ stage: "replying", reply: "" }), "Replying");
  assert.equal(stands({ stage: "replying", reply: "It is, and" }), "Replying: It is, and");
});

it("says what the session said back once it has, and why a talk never arrived", () => {
  assert.equal(stands({ stage: "replied", reply: "It is." }), "It is.");
  assert.equal(stands({ stage: "read", reply: "It is." }), "It is.", "an answer he read is gone");
  assert.equal(
    stands({ stage: "failed", why: "TERN01 has ended" }),
    "Never delivered: TERN01 has ended",
  );
  assert.equal(stands({ stage: "a stage from later" }), "");
});

it("leaves out a session with no words of his, and says none until the daemon has told", () => {
  const empty = [talk("2026-12-12T00:02:00Z", { words: "  " }), "not a talk", 7];
  assert.deepEqual(talksOf(told(empty)), []);
  assert.deepEqual(talksOf(told([talk("2026-12-12T00:02:00Z")], "")), []);
  assert.deepEqual(talksOf(told("not a list" as unknown as unknown[])), []);
  assert.deepEqual(talksOf(undefined), []);
});

/** A web of two sessions, with `talks` as the daemon's were read. */
function talked(talks: ReturnType<typeof talksOf>) {
  const web = webOf(
    reading({
      cells: [
        { name: "TERN01", type: "session", standing: "moving", machine: "kestrel" },
        { name: "TERN02", type: "session", standing: "dormant", machine: "kestrel" },
        { name: "TERN03", type: "session", standing: "needs-you", asks: "Which sail?" },
      ],
      forages: [
        {
          cell: "TERN01",
          purpose: "",
          documents: [{ kind: "plan", title: "Mend the Seam", ticked: 7, steps: 12 }],
        },
      ],
      looks: [{ id: "a1", cell: "TERN01", title: "The Seam Is Mended", says: "" }],
      talks,
    }),
  );
  assert.ok(web);
  return web;
}

it("opens a cell to what he last said to it, before its looks and what it keeps", () => {
  const web = talked([
    { address: "TERN01", words: "Is the seam mended?", stands: "It is." },
    { address: "GONE99", words: "To a cell the map doesn't hold", stands: "Sent" },
  ]);
  const rows = openedOf(web, "TERN01")?.rows ?? [];
  assert.deepEqual(
    rows.map((row) => [row.kind, row.what]),
    [
      ["talk", "Is the seam mended?"],
      ["look", "The Seam Is Mended"],
      ["document", "Mend the Seam"],
    ],
  );
  assert.deepEqual([rows[0]?.says, rows[0]?.href], ["It is.", null]);
  assert.deepEqual(openedOf(web, "TERN02")?.rows, []);
  assert.equal(web.talks.has("GONE99"), false, "a talk is kept for a cell the map doesn't hold");
});

it("offers a Talk first to a session at work and to one parked, and none to one that asks", () => {
  const offered = (id: string): string[] =>
    (openedOf(talked([]), id)?.acts ?? []).map((each) => `${each.words} ${each.key}`);
  allow(["talk", "pause", "wake"]);
  try {
    assert.deepEqual(offered("TERN01"), ["Talk t", "Pause p"]);
    assert.deepEqual(offered("TERN02"), ["Talk t", "Wake z"]);
    assert.deepEqual(offered("TERN03"), ["Pause p"], "a Talk is offered over what a cell asks");
    allow(["pause", "wake"]);
    assert.deepEqual(offered("TERN01"), ["Pause p"], "a Talk is offered that would be refused");
  } finally {
    allow([]);
  }
});

it("asks his words of the node's feed as a talk, and says at the foot where they were said", () => {
  const sockets: StandIn[] = [];
  const said: string[] = [];
  sayTo("TERN01", "Is the seam mended?", (words) => said.push(words), {
    clock: new Hands(),
    page: "http://live.localhost:8484/mycelium/#cell=TERN01",
    connect: (url: string) => {
      const socket = new StandIn(url);
      sockets.push(socket);
      return socket;
    },
  });
  const [socket] = sockets;
  assert.ok(socket, "the talk opened no socket");
  socket.onopen?.();
  assert.equal(socket.url, "ws://live.localhost:8484/feed/node");
  assert.deepEqual(socket.sent.at(-1), {
    id: 2,
    ask: "act",
    act: "talk",
    address: "TERN01",
    text: "Is the seam mended?",
  });
  socket.tell({ id: 2, acted: { act: "talk", address: "TERN01", machine: "kestrel" } });
  assert.deepEqual(said, ["", "Said on kestrel."]);
});
