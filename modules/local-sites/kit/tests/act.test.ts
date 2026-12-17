// What a page may ask of a feed, and one act asked of it, over a stand-in
// socket and clock: what is sent, what the page is told of each answer, and
// that it is told once where the server says nothing.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import { act, type Offered, type Outcome, offered, UNANSWERED, WAIT } from "../act.ts";
import { Hands } from "./hands.ts";
import { StandIn } from "./stand-in.ts";

/** A page on the acting name, its sockets stand-ins and its clock moved by hand. */
function reached() {
  const sockets: StandIn[] = [];
  const clock = new Hands();
  const reaching = {
    clock,
    page: "http://live.localhost:8484/mycelium/#cell=SKIFF7",
    connect: (url: string) => {
      const socket = new StandIn(url);
      sockets.push(socket);
      return socket;
    },
  };
  const socket = (): StandIn => {
    const last = sockets.at(-1);
    assert.ok(last, "the ask opened a socket");
    return last;
  };
  return { reaching, socket, clock };
}

/** A pause asked for SKIFF7, with what the page was told of it. */
function paused() {
  const { reaching, socket, clock } = reached();
  const told: Outcome[] = [];
  act("node", { act: "pause", address: "SKIFF7" }, (outcome) => told.push(outcome), reaching);
  socket().onopen?.();
  return { socket, clock, told };
}

it("a page is told the acts its feed takes, and nowhere else to ask them", () => {
  const { reaching, socket } = reached();
  const told: Offered[] = [];
  offered("node", (heard) => told.push(heard), reaching);
  socket().onopen?.();
  assert.equal(socket().url, "ws://live.localhost:8484/feed/node");
  assert.deepEqual(socket().sent, [{ id: 1, ask: "hello" }]);
  socket().tell({ id: 1, version: 1, domain: "local-sites", acts: ["pause", "stop"] });
  assert.deepEqual(told, [{ acts: ["pause", "stop"], acting: null, prove: null }]);
  assert.ok(socket().closed, "the socket stayed open after its answer");
});

it("a barred page is told no act and the origin that may ask one", () => {
  const { reaching, socket } = reached();
  const told: Offered[] = [];
  offered("node", (heard) => told.push(heard), reaching);
  socket().onopen?.();
  socket().tell({ id: 1, acts: [], acting: "http://live.localhost:8484" });
  assert.deepEqual(told, [{ acts: [], acting: "http://live.localhost:8484", prove: null }]);
});

it("a server that names no acts, as an older one does, offers none", () => {
  const { reaching, socket } = reached();
  const told: Offered[] = [];
  offered("node", (heard) => told.push(heard), reaching);
  socket().onopen?.();
  socket().tell({ id: 1, version: 1, domain: "local-sites", acts: "pause", acting: 7 });
  assert.deepEqual(told, [{ acts: [], acting: null, prove: null }]);
});

it("an act is asked by its name and its address, and nothing else", () => {
  const { socket } = paused();
  assert.deepEqual(socket().sent, [
    { id: 1, ask: "hello" },
    { id: 2, ask: "act", act: "pause", address: "SKIFF7" },
  ]);
});

it("an answer is asked with the want, the choice and the raising it picks, where shown one", () => {
  const { reaching, socket } = reached();
  const picks = { want: "question@2026-12-16T20:00:00.000Z", raised: 2, value: "yes" };
  act("node", { act: "answer", address: "SKIFF7", picks }, () => undefined, reaching);
  socket().onopen?.();
  const asked = { id: 2, ask: "act", act: "answer", address: "SKIFF7" };
  assert.deepEqual(socket().sent[1], { ...asked, want: picks.want, value: "yes", raised: 2 });
  const unraised = reached();
  const unshown = { act: "answer", address: "SKIFF7", picks: { ...picks, raised: null } };
  act("node", unshown, () => undefined, unraised.reaching);
  unraised.socket().onopen?.();
  assert.deepEqual(unraised.socket().sent[1], { ...asked, want: picks.want, value: "yes" });
});

it("an answer no session heard is told as kept, and one that went as done", () => {
  const { socket, told } = paused();
  socket().tell({ id: 2, acted: { act: "answer", address: "SKIFF7", kept: true } });
  assert.deepEqual(told, [{ acted: true, machine: null, kept: true }]);
});

it("an act the node took is told done, with the machine it was put on", () => {
  const { socket, told } = paused();
  socket().tell({ id: 1, version: 1, domain: "local-sites" });
  assert.deepEqual(told, [], "the hello's answer was read as the act's");
  socket().tell({ id: 2, acted: { act: "pause", address: "SKIFF7", machine: "kestrel" } });
  assert.deepEqual(told, [{ acted: true, machine: "kestrel" }]);
  assert.ok(socket().closed, "the socket stayed open after its answer");
});

it("what refuses an act is told whole, in the refuser's own words", () => {
  const { socket, told } = paused();
  const why = "SKIFF7 is parked, so it can't be paused; wake it first";
  socket().tell({ id: 2, error: { code: "node-refused", message: why } });
  assert.deepEqual(told, [{ acted: false, why }]);
});

it("an act the server never answers is told once, when its wait is over", () => {
  const { socket, clock, told } = paused();
  clock.pass(WAIT - 1);
  assert.deepEqual(told, [], "the page gave up before the server's time was over");
  clock.pass(1);
  assert.deepEqual(told, [{ acted: false, why: UNANSWERED }]);
  socket().tell({ id: 2, acted: { machine: "kestrel" } });
  socket().onclose?.();
  assert.equal(told.length, 1, "an act was told of twice");
});

it("a socket that closes before the answer is told as no answer", () => {
  const { socket, clock, told } = paused();
  socket().onclose?.();
  assert.deepEqual(told, [{ acted: false, why: UNANSWERED }]);
  clock.pass(WAIT);
  assert.equal(told.length, 1, "an act was told of twice");
});
