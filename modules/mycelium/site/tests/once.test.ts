// One read of the node over the sites' server: what it asks, a kind whole
// or the records a few keys name; the records it answers with; and each
// way it ends with none, a refusal, a daemon that doesn't answer, a socket
// that closes first and no answer in time, said in words the page can say.
// The socket is closed however the read ends.

import assert from "node:assert/strict";
import { test as it } from "node:test";
import type { Clock } from "../../../local-sites/kit/feed.ts";
import { StandIn } from "../../../local-sites/kit/tests/stand-in.ts";
import { type Reading, readOnce } from "../once.ts";

/** A clock a case winds by hand: what waits on it, and how long each waits. */
function wound(): Clock & { readonly waits: { ms: number; then: () => void; live: boolean }[] } {
  const waits: { ms: number; then: () => void; live: boolean }[] = [];
  return {
    waits,
    now: () => 0,
    later: (ms, then) => {
      const wait = { ms, then, live: true };
      waits.push(wait);
      return () => {
        wait.live = false;
      };
    },
  };
}

/** A read of `reading` begun over a stand-in socket, with the socket and the clock it uses. */
function begun(reading: Reading) {
  const sockets: StandIn[] = [];
  const clock = wound();
  const read = readOnce(reading, {
    connect: (url) => {
      const socket = new StandIn(url);
      sockets.push(socket);
      return socket;
    },
    clock,
    page: "http://mycelium.localhost:8080/",
  });
  const [socket] = sockets;
  assert.ok(socket, "the read opened no socket");
  return { read, socket, clock };
}

const TALKED: Reading = { feed: "node", kind: "talked" };

it("asks the feed for its kind whole, and answers the records the node gives", async () => {
  const { read, socket, clock } = begun(TALKED);
  assert.equal(socket.url, "ws://mycelium.localhost:8080/feed/node", "the node's feed");
  assert.deepEqual(socket.sent, [], "nothing is sent before the socket opens");
  socket.onopen?.();
  assert.deepEqual(socket.sent, [
    { id: 1, ask: "hello" },
    { id: 2, ask: "list", kind: "talked" },
  ]);
  socket.tell({ state: "live" });
  socket.tell({ id: 1, hello: "node" });
  socket.tell("not a line of JSON");
  socket.tell({
    id: 2,
    records: [{ key: "talked:a", at: "a" }, "stray", { at: "no key" }, { key: "talked:b" }],
  });
  assert.deepEqual(await read, [{ key: "talked:a", at: "a" }, { key: "talked:b" }]);
  assert.equal(socket.closed, true, "the socket is closed as the read ends");
  assert.deepEqual(
    clock.waits.map((wait) => [wait.ms, wait.live]),
    [[20_000, false]],
    "and nothing waits on it after",
  );
});

it("asks for the records its keys name where it has some", async () => {
  const keys = ["talked:2026-12-12T10:00:00Z", "talked:2026-12-12T10:10:00Z"];
  const { read, socket } = begun({ ...TALKED, keys });
  socket.onopen?.();
  assert.deepEqual(socket.sent[1], { id: 2, ask: "get", keys });
  socket.tell({ id: 2, records: [] });
  assert.deepEqual(await read, []);
});

it("ends with why the node refused, in the node's own words", async () => {
  const { read, socket } = begun(TALKED);
  socket.onopen?.();
  socket.tell({ id: 2, error: { message: "this node tells no talked" } });
  await assert.rejects(read, { message: "this node tells no talked" });
  assert.equal(socket.closed, true);
});

it("ends where the feed's daemon doesn't answer, saying why where the feed does", async () => {
  const told = begun(TALKED);
  told.socket.onopen?.();
  told.socket.tell({ id: 2, state: "unreachable", reason: "the node is not running" });
  await assert.rejects(told.read, { message: "the node is not running" });
  const untold = begun(TALKED);
  untold.socket.onopen?.();
  untold.socket.tell({ id: 2 });
  await assert.rejects(untold.read, { message: "the node didn't answer" });
});

it("ends where the socket closes first, and where no answer comes in time", async () => {
  const shut = begun(TALKED);
  shut.socket.onclose?.();
  await assert.rejects(shut.read, { message: "the sites' server can't be reached" });
  const slow = begun(TALKED);
  slow.socket.onopen?.();
  slow.clock.waits[0]?.then();
  await assert.rejects(slow.read, { message: "the node took too long to answer" });
  assert.equal(slow.socket.closed, true);
});

it("takes the first end as the read's, whatever comes after", async () => {
  const { read, socket } = begun(TALKED);
  socket.onopen?.();
  socket.tell({ id: 2, records: [{ key: "talked:a" }] });
  socket.tell({ id: 2, error: { message: "late" } });
  socket.onclose?.();
  assert.deepEqual(await read, [{ key: "talked:a" }]);
});
