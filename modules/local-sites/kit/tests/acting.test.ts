// Where a page may act, found: where a page told the acting name goes,
// once; and how a page whose browser isn't proven as his has it proven,
// once, waits on that a minute, and hands on the acts it is told.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { ASKS_MS, movedTo, PROVE, PROVING_MS, seekActs } from "../acting.ts";
import { Hands } from "./hands.ts";
import { StandIn } from "./stand-in.ts";

const LIVE = "http://live.localhost:8484";
const PLAIN = "http://sites.localhost:8484/home/#device=hall";
const WORDS = { proving: "proving", proven: "proven", unproven: "unproven" };

it("a page told the acting name goes there, to the same place, marked as moved", () => {
  assert.equal(movedTo(PLAIN, LIVE), "http://live.localhost:8484/home/?moved=#device=hall");
  assert.equal(
    movedTo("http://localhost:8484/mycelium/?a=1#network=harbour", LIVE),
    "http://live.localhost:8484/mycelium/?a=1&moved=#network=harbour",
  );
});

it("a page that moved once follows no second word to move", () => {
  const moved = movedTo(PLAIN, LIVE);
  assert.ok(moved);
  assert.equal(movedTo(moved, "http://other.localhost:8484"), null);
});

it("a page stays where it was told nowhere, is there already, or was told no web origin", () => {
  assert.equal(movedTo(PLAIN, null), null);
  assert.equal(movedTo(`${LIVE}/home/`, LIVE), null);
  assert.equal(movedTo(PLAIN, "live.localhost"), null);
  assert.equal(movedTo(PLAIN, "javascript:alert(1)"), null);
});

/** What the server's hello says of the acts a page may ask, and of proving its browser. */
interface Hello {
  readonly acts: readonly string[];
  readonly acting?: string;
  readonly prove?: string;
}

/**
 * A page at `here` seeking where it may act on net's feed: what it said,
 * followed, went to and was handed, how often it asked, a clock moved by
 * hand and a server's word given by hand.
 */
function seeking(here = `${LIVE}/home/`) {
  const sockets: StandIn[] = [];
  const clock = new Hands();
  const done = {
    said: [] as string[],
    followed: [] as string[],
    went: [] as string[],
    heard: [] as string[][],
  };
  seekActs(
    "net",
    {
      here: () => here,
      go: (to) => done.went.push(to),
      follow: (link) => done.followed.push(link),
      now: clock.now,
      say: (words) => done.said.push(words),
      heard: (acts) => done.heard.push([...acts]),
    },
    WORDS,
    {
      page: here,
      clock,
      connect: (url) => {
        const socket = new StandIn(url);
        sockets.push(socket);
        return socket;
      },
    },
  );
  /** Answers the page's last ask of what it may do with `hello`. */
  const told = (hello: Hello): void => {
    const socket = sockets.at(-1);
    assert.ok(socket, "the page asked what it may do");
    socket.onopen?.();
    socket.tell({ id: 1, version: 1, ...hello });
  };
  return { done, told, waited: () => clock.pass(ASKS_MS), asks: () => sockets.length };
}

it("a page told its acts hands them on and says nothing of proving", () => {
  const { done, told, asks } = seeking();
  told({ acts: ["home"] });
  assert.deepEqual(done.heard, [["home"]]);
  assert.deepEqual(done.said, []);
  assert.deepEqual(done.followed, []);
  assert.equal(asks(), 1);
});

it("a page told the acting name goes there and hands on nothing", () => {
  const { done, told } = seeking(PLAIN);
  told({ acts: [], acting: LIVE });
  assert.deepEqual(done.went, ["http://live.localhost:8484/home/?moved=#device=hall"]);
  assert.deepEqual(done.heard, [], "a page that went drew acts as well");
});

it("a page whose browser isn't proven follows the server's link once, and says so", () => {
  const { done, told, waited, asks } = seeking();
  told({ acts: [], prove: PROVE });
  assert.deepEqual(done.followed, [PROVE]);
  assert.equal(done.said.at(-1), WORDS.proving);
  waited();
  assert.equal(asks(), 2, "the page never asked again what it may do");
  told({ acts: [], prove: PROVE });
  assert.deepEqual(done.followed, [PROVE], "the link was followed a second time");
});

it("a page hands on its acts and says so once its browser is proven", () => {
  const { done, told, waited, asks } = seeking();
  told({ acts: [], prove: PROVE });
  waited();
  told({ acts: ["home"] });
  assert.equal(done.said.at(-1), WORDS.proven);
  assert.deepEqual(done.heard, [[], ["home"]]);
  waited();
  assert.equal(asks(), 2, "a proven page went on asking");
});

it("a page never proven asks for a minute, then says how to prove it and asks no more", () => {
  const { done, told, waited, asks } = seeking();
  const each = PROVING_MS / ASKS_MS;
  for (let asked = 0; asked < each; asked += 1) {
    told({ acts: [], prove: PROVE });
    assert.equal(done.said.at(-1), WORDS.proving, `given up on after ${asked} s`);
    waited();
  }
  told({ acts: [], prove: PROVE });
  assert.equal(done.said.at(-1), WORDS.unproven);
  waited();
  assert.equal(asks(), each + 1, "the page asked on past its minute");
});

it("a page follows no link but the one the server is known to name", () => {
  const { done, told, waited, asks } = seeking();
  told({ acts: [], prove: "https://elsewhere.example/proven" });
  assert.deepEqual(done.followed, []);
  assert.deepEqual(done.said, []);
  waited();
  assert.equal(asks(), 1);
});
