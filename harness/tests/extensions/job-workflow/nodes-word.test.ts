/**
 * A session its node regrew reads what went with its old hold before it
 * is told to carry on: on a worker machine the cut-off notice waits for
 * the first read of the session's inboxes, and says the node's word
 * first where that read holds one.
 *
 * On 16 December 2026 a regrown session was told «rerun what still
 * matters» as it started, acted on it eleven seconds after its regrow,
 * and read only then that its commands and senses were gone.
 */

import { EventEmitter } from "node:events";
import { afterEach, describe, expect, it, vi } from "vitest";
import { NODES_WORD_WAIT_MS } from "../../../extensions/job-workflow/nodes-word.ts";
import {
	offerRegrownWord,
	saySteersFirstRead,
} from "../../../lib/mesh/regrown-word.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { activate, killedLog } from "./support/cut-off-session.ts";

/** Where a worker machine's environment names its node's socket. */
const SOCKET = "/run/skiff/worker.sock";

/** What a node says as it regrows a session. */
const REGREW =
	"This machine's node regrew you at 20:41:56Z, asked by the cell KESTRL: your hold b29e6226 ran a program that was not presenting, and was ended with it. What ran in the old hold went with it.";

/** What the notice says of the cut-off itself. */
const OWN = /mid-run, and nothing has resumed it since/;

/** Let what was put off a tick run. */
const tick = () => new Promise((resolve) => setImmediate(resolve));

afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
});

/**
 * A session killed mid-run and started again: on a worker machine, or
 * on one no node regrows a session on, as the test setup leaves it.
 */
async function returned(where: "worker" | "elsewhere") {
	if (where === "worker") vi.stubEnv(WORKER_SOCKET_VARIABLE, SOCKET);
	const pi = activate(killedLog(), new EventEmitter());
	await pi.fire("session_start", { reason: "startup" });
	return pi;
}

describe("a cut-off notice on a worker machine", () => {
	it("waits for the first read of the session's inboxes", async () => {
		const pi = await returned("worker");

		expect(pi.said, "before its inboxes are read").toEqual([]);
	});

	it("says its node's word first, as one notice, and leaves the steerer none to hand over", async () => {
		const pi = await returned("worker");

		const taken = offerRegrownWord(pi.events, "s1", REGREW);

		expect(taken, "the word was taken to be said with the notice").toBe(true);
		expect(pi.said, "one notice").toHaveLength(1);
		const [notice] = pi.said;
		expect(notice).toMatch(OWN);
		expect(
			notice?.indexOf(REGREW),
			"the node's word, whole and before the harness's own",
		).toBeLessThan(notice?.search(OWN) ?? -1);
		expect(notice?.indexOf(REGREW), "the node's word is in it").not.toBe(-1);

		saySteersFirstRead(pi.events, "s1");
		await tick();
		expect(pi.said, "said once").toHaveLength(1);
	});

	it("is said alone once the read ends holding no word of a regrow", async () => {
		const pi = await returned("worker");

		saySteersFirstRead(pi.events, "s1");
		await tick();

		expect(pi.said, "the notice alone").toHaveLength(1);
		expect(pi.said[0]).toMatch(OWN);
		expect(pi.said[0], "no word of a regrow").not.toContain("regrew");
		expect(
			offerRegrownWord(pi.events, "s1", REGREW),
			"a word that comes later is the steerer's to hand over",
		).toBe(false);
	});

	it("is said alone where nothing says the inboxes were read", async () => {
		vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
		const pi = await returned("worker");

		await vi.advanceTimersByTimeAsync(NODES_WORD_WAIT_MS - 1);
		expect(pi.said, "inside its bound").toEqual([]);
		await vi.advanceTimersByTimeAsync(1);

		expect(pi.said, "at its bound").toHaveLength(1);
		expect(pi.said[0]).toMatch(OWN);
	});

	it("hears no other session's read or word", async () => {
		const pi = await returned("worker");

		saySteersFirstRead(pi.events, "s2");
		await tick();
		const taken = offerRegrownWord(pi.events, "s2", REGREW);

		expect(taken, "another session's word").toBe(false);
		expect(pi.said, "still waiting on its own").toEqual([]);
	});

	it("goes to the runtime a reload starts, and is left to the next start by any other end", async () => {
		const reloading = await returned("worker");
		await reloading.fire("session_shutdown", { reason: "reload" });
		expect(reloading.said, "said as the runtime is replaced").toHaveLength(1);

		const quitting = await returned("worker");
		await quitting.fire("session_shutdown", { reason: "quit" });
		saySteersFirstRead(quitting.events, "s1");
		await tick();
		expect(quitting.said, "unsaid by a session that ended").toEqual([]);
	});
});

describe("a cut-off notice where no node regrows a session", () => {
	it("is said at once, as before", async () => {
		const pi = await returned("elsewhere");

		expect(pi.said, "at its start").toHaveLength(1);
		expect(pi.said[0]).toMatch(OWN);
	});

	it("takes no word of a regrow, which the steerer hands over", async () => {
		const pi = await returned("elsewhere");

		expect(
			offerRegrownWord(pi.events, "s1", REGREW),
			"nothing is held to say it with",
		).toBe(false);
	});
});

describe("a node's word offered where nothing was cut off", () => {
	it("is taken by nobody", async () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, SOCKET);
		const pi = activate([], new EventEmitter());
		await pi.fire("session_start", { reason: "startup" });

		expect(
			offerRegrownWord(pi.events, "s1", REGREW),
			"no notice waits for it",
		).toBe(false);
		expect(pi.said, "nothing is said for it here").toEqual([]);
	});
});
