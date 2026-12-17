// The map's acts as the page asks them: where a page told the acting name
// goes, once; which press of an act asked twice is the one that asks; and
// what is said of an act done or refused; and how a page whose browser
// isn't proven as his has it proven, once, and waits on that a minute.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Socket } from "../../../local-sites/kit/feed.ts";
import {
  ARMED_MS,
  ASKS_MS,
  Armed,
  armedWords,
  hearActs,
  movedTo,
  PROVE,
  PROVEN,
  PROVING,
  PROVING_MS,
  type Press,
  saidOf,
  UNPROVEN,
} from "../acting.ts";

const LIVE = "http://live.localhost:8484";
const PLAIN = "http://sites.localhost:8484/mycelium/#cell=SKIFF7";

/** A press of `act` for SKIFF7, asked twice where `twice`. */
const press = (act: Press["act"], twice: boolean, address = "SKIFF7"): Press => ({
  act,
  address,
  key: "x",
  words: "Stop",
  twice,
});

it("a page told the acting name goes there, to the same cell, marked as moved", () => {
  assert.equal(movedTo(PLAIN, LIVE), "http://live.localhost:8484/mycelium/?moved=#cell=SKIFF7");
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
  assert.equal(movedTo(`${LIVE}/mycelium/`, LIVE), null);
  assert.equal(movedTo(PLAIN, "live.localhost"), null);
  assert.equal(movedTo(PLAIN, "javascript:alert(1)"), null);
});

it("an act asked once is asked at its first press", () => {
  assert.equal(new Armed().asks(press("pause", false), 0), true);
});

it("an act asked twice is asked at its second press, and the first says so", () => {
  const armed = new Armed();
  assert.equal(armed.asks(press("stop", true), 1000), false);
  assert.equal(armedWords(press("stop", true)), "Press x again to stop it.");
  assert.equal(armed.asks(press("stop", true), 1000 + ARMED_MS), true);
  assert.equal(
    armed.asks(press("stop", true), 1001 + ARMED_MS),
    false,
    "a third press asked again",
  );
});

it("a second press too late, of another act or for another cell is a first", () => {
  const armed = new Armed();
  armed.asks(press("stop", true), 0);
  assert.equal(armed.asks(press("stop", true), ARMED_MS + 1), false, "a late press asked");
  armed.asks(press("stop", true), 0);
  assert.equal(armed.asks(press("close", true), 1), false, "another act's press asked");
  assert.equal(armed.asks(press("close", true, "TERN02"), 2), false, "another cell's press asked");
  armed.asks(press("stop", true), 10);
  armed.asks(press("pause", false), 11);
  assert.equal(armed.asks(press("stop", true), 12), false, "a press between two didn't let go");
});

it("says an act done, with the machine it was put on where the node said", () => {
  assert.equal(saidOf("pause", { acted: true, machine: "kestrel" }), "Paused on kestrel.");
  assert.equal(saidOf("close", { acted: true, machine: null }), "Closed.");
});

it("says what refused an act in the refuser's own words, whole", () => {
  const why = "SKIFF7 is parked, so it can't be paused; wake it first";
  assert.equal(saidOf("pause", { acted: false, why }), why);
});

/** What the server's hello says of the acts a page may ask, and of proving its browser. */
interface Hello {
  readonly acts: readonly string[];
  readonly prove?: string;
}

/**
 * The map on the acting name with nothing of a browser under it: what it said at the foot
 * and followed, how often it asked what it may do, and a clock and a server's word by hand.
 */
function unproven() {
  const sockets: Socket[] = [];
  const waiting: (() => void)[] = [];
  const done = { said: [] as string[], followed: [] as string[], drawn: 0 };
  let at = 0;
  hearActs(
    {
      root: { addEventListener: () => undefined } as unknown as HTMLElement,
      redraw: () => {
        done.drawn += 1;
      },
      say: (words) => done.said.push(words),
      here: () => `${LIVE}/mycelium/#cell=SKIFF7`,
      go: (to) => assert.fail(`the page went to ${to}`),
      follow: (link) => done.followed.push(link),
      talk: (address) => assert.fail(`a line was opened for ${address}`),
      now: () => at,
    },
    {
      page: `${LIVE}/mycelium/`,
      clock: {
        now: () => at,
        later: (_milliseconds, then) => {
          waiting.push(then);
          return () => undefined;
        },
      },
      connect: () => {
        const socket: Socket = {
          onopen: null,
          onmessage: null,
          onclose: null,
          send: () => undefined,
          close: () => undefined,
        };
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
    socket.onmessage?.({ data: JSON.stringify({ id: 1, version: 1, ...hello }) });
  };
  /** Moves the clock on a wait between two asks, running what waited on it. */
  const waited = (): void => {
    at += ASKS_MS;
    for (const then of waiting.splice(0)) {
      then();
    }
  };
  return { done, told, waited, asks: () => sockets.length };
}

it("a page whose browser isn't proven follows the server's link once, and says so", () => {
  const { done, told, waited, asks } = unproven();
  told({ acts: [], prove: PROVE });
  assert.deepEqual(done.followed, [PROVE]);
  assert.equal(done.said.at(-1), PROVING);
  waited();
  assert.equal(asks(), 2, "the page never asked again what it may do");
  told({ acts: [], prove: PROVE });
  assert.deepEqual(done.followed, [PROVE], "the link was followed a second time");
});

it("a page draws its acts and says so once its browser is proven", () => {
  const { done, told, waited, asks } = unproven();
  told({ acts: [], prove: PROVE });
  waited();
  told({ acts: ["pause"] });
  assert.equal(done.said.at(-1), PROVEN);
  assert.equal(done.drawn, 2, "the page wasn't drawn again with its acts");
  waited();
  assert.equal(asks(), 2, "a proven page went on asking");
});

it("a page never proven asks for a minute, then says how to prove it and asks no more", () => {
  const { done, told, waited, asks } = unproven();
  const each = PROVING_MS / ASKS_MS;
  for (let asked = 0; asked < each; asked += 1) {
    told({ acts: [], prove: PROVE });
    assert.equal(done.said.at(-1), PROVING, `given up on after ${asked} s`);
    waited();
  }
  told({ acts: [], prove: PROVE });
  assert.equal(done.said.at(-1), UNPROVEN);
  waited();
  assert.equal(asks(), each + 1, "the page asked on past its minute");
});

it("a page follows no link but the one the server is known to name", () => {
  const { done, told, waited, asks } = unproven();
  told({ acts: [], prove: "https://elsewhere.example/proven" });
  assert.deepEqual(done.followed, []);
  assert.deepEqual(done.said, []);
  waited();
  assert.equal(asks(), 1);
});

it("a page that never had to prove its browser says nothing of it", () => {
  const { done, told } = unproven();
  told({ acts: ["pause"] });
  assert.deepEqual(done.said, []);
  assert.deepEqual(done.followed, []);
});
