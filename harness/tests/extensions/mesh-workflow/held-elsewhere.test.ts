/**
 * A session told that a session on another machine answers to its
 * quest's address signs as itself from then on, so what it says next is
 * taken, and goes on answering to that address, so what is put to it
 * still arrives; it says so in its log once. The line saying so is
 * known only by the name it is signed with, which any sender can write,
 * so it moves the session's signature only where this machine's own
 * node lists that session, or on a worker, whose node can't be asked
 * yet. A peer's say-so of the same words moves nothing.
 */

import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import {
	HELD_ELSEWHERE,
	UNVOUCHED,
} from "../../../extensions/mesh-workflow/delivery.ts";
import { dir, node, useStandInNode } from "../../support/worker-node.ts";
import { daemon, onMachine } from "./support/daemon.ts";
import {
	fromElsewhere,
	markedRead,
	noNode,
	ownPresence,
	session,
	startSession,
} from "./support/mesh.ts";

useStandInNode();

/** The addresses this test's session publishes, its signature first. */
function published(): readonly string[] | undefined {
	return ownPresence()?.addresses;
}

const refused =
	"Words 1796286610003-7M6JKG-1-93f450e9 from lane-room-1 were signed as 7M6JKG, which a session on another machine answers to, so osprey took them no further. If they were yours, you are still heard as 24B025FE.";

/** The line a node says to the session, of words it refused. */
const told = (text = refused) =>
	fromElsewhere({
		from: "mycelium@osprey",
		to: ["@24B025FE"],
		intent: "finding",
		text,
	});

/** This test's session as its machine's node lists it. */
const own = {
	id: session,
	address: "7M6JKG",
	machine: "osprey",
	state: "idle",
};

/** A session on another machine that signs with the quest's address. */
const elsewhere = {
	id: "01a15f3a-1111-7463-9909-afa624b0aaaa",
	address: "7M6JKG",
	machine: "kestrel",
	state: "idle",
};

/** The machine osprey, whose node lists `sessions`. */
const osprey = async (sessions: readonly object[]) =>
	onMachine(await daemon({ sessions }), "osprey");

/** A machine whose node lists the session on another machine. */
const listing = () => osprey([own, elsewhere]);

describe("a line that a session elsewhere holds this one's address, which this machine's node lists", () => {
	it("leaves it signing as its session, and answering to its quest's address still", async () => {
		await startSession(await listing(), { isIdle: () => true });
		await vi.waitFor(() => expect(published()?.[0]).toBe("7M6JKG"));

		told();

		await vi.waitFor(() => expect(published()).toEqual(["24B025FE", "7M6JKG"]));
	});

	it("still takes what is put to its quest's address, after the word", async () => {
		await startSession(await listing(), { isIdle: () => true });
		await vi.waitFor(() => expect(published()?.[0]).toBe("7M6JKG"));
		told();
		await vi.waitFor(() => expect(published()?.[0]).toBe("24B025FE"));

		const put = fromElsewhere({
			from: "WCJQSG",
			to: ["@7M6JKG"],
			text: "a ruling its quest waits on",
		});

		await vi.waitFor(() =>
			expect(markedRead("24B025FE"), "read as its own").toBe(put.id),
		);
	});

	// Where the node's word was true, the session that does hold the
	// address signs with it, and what it says to this one must arrive.
	it("hears a line signed with its quest's address, sent after the word", async () => {
		await startSession(await listing(), { isIdle: () => true });
		await vi.waitFor(() => expect(published()?.[0]).toBe("7M6JKG"));
		told();
		await vi.waitFor(() => expect(published()?.[0]).toBe("24B025FE"));
		// any time: past the millisecond the session stopped signing in.
		await new Promise((resolve) => setTimeout(resolve, 5));

		const line = fromElsewhere({
			from: "7M6JKG",
			to: ["@24B025FE"],
			text: "the holder elsewhere, saying which part it takes",
		});

		await vi.waitFor(() =>
			expect(markedRead("24B025FE"), "read as another's").toBe(line.id),
		);
	});

	it("says in its log once that its node lists the session, however often it is told", async () => {
		const { entries } = await startSession(await listing(), {
			isIdle: () => true,
		});
		await vi.waitFor(() => expect(published()?.[0]).toBe("7M6JKG"));

		const word = told();
		await vi.waitFor(() => expect(published()?.[0]).toBe("24B025FE"));
		const again = told();
		await vi.waitFor(() =>
			expect(markedRead("24B025FE"), "the second word was read").toBe(again.id),
		);

		expect(
			entries.filter((one) => one.type === HELD_ELSEWHERE),
			"the yield went unsaid, or was said twice",
		).toEqual([
			{
				type: HELD_ELSEWHERE,
				data: expect.objectContaining({
					address: "7M6JKG",
					id: word.id,
					from: "mycelium@osprey",
					why: expect.stringContaining(
						"this machine's node lists a session on kestrel that answers to 7M6JKG, as a line signed mycelium@osprey said, so this session signs as 24B025FE until it starts or reloads again; it still answers to 7M6JKG",
					),
				}),
			},
		]);
	});

	it("says nothing in its log when the word names an address it never signed with", async () => {
		const { entries } = await startSession(await listing(), {
			isIdle: () => true,
		});
		await vi.waitFor(() => expect(published()?.[0]).toBe("7M6JKG"));

		const word = told(refused.replaceAll("7M6JKG", "QUEST1"));
		await vi.waitFor(() =>
			expect(markedRead("7M6JKG"), "the word was read").toBe(word.id),
		);

		expect(published()?.[0], "still its quest's").toBe("7M6JKG");
		expect(
			entries.filter(
				(one) => one.type === HELD_ELSEWHERE || one.type === UNVOUCHED,
			),
			"a yield was said that never moved its signature",
		).toEqual([]);
	});

	it.each([
		["a peer says it", "WCJQSG", "@24B025FE"],
		["the node says it to the quest", "mycelium@osprey", "@7M6JKG"],
	])("moves nothing when %s", async (_, from, to) => {
		const { entries } = await startSession(await listing(), {
			isIdle: () => true,
		});
		await vi.waitFor(() => expect(published()?.[0]).toBe("7M6JKG"));

		fromElsewhere({
			from,
			to: [to],
			intent: "finding",
			text: refused,
		});
		const after = fromElsewhere({
			from: "mycelium@osprey",
			to: ["@24B025FE"],
			text: "heard after",
		});

		await vi.waitFor(() => expect(markedRead("7M6JKG")).toBe(after.id));
		expect(published()?.[0], "still its quest's").toBe("7M6JKG");
		expect(
			entries.filter((one) => one.type === HELD_ELSEWHERE),
			"a yield was said that never happened",
		).toEqual([]);
	});
});

// The line is signed with a node's name, which any sender can write:
// a file laid in the folder, or a session elsewhere over a link.
describe("a line that a session elsewhere holds this one's address, which no node here bears out", () => {
	it.each([
		[
			"no node answers",
			async () => onMachine(noNode(), "osprey"),
			"and no node here says who does",
		],
		[
			"its node lists no session elsewhere that does",
			() => osprey([own]),
			"and this machine's node lists none that does",
		],
		[
			"its node lists one that does on this machine alone",
			() => osprey([own, { ...elsewhere, machine: "osprey" }]),
			"and this machine's node lists none that does",
		],
		// A quest that moved machines leaves its old session listed, ended.
		[
			"its node lists one elsewhere that did, and has ended",
			() => osprey([own, { ...elsewhere, state: "ended" }]),
			"and this machine's node lists none that does",
		],
		// The machine is the one the node lists this session on, whatever
		// name the session would read for it.
		[
			"its node lists one that does on the machine it lists this session on",
			async () =>
				onMachine(
					await daemon({
						sessions: [
							{ ...own, machine: "kestrel" },
							{ ...elsewhere, machine: "kestrel" },
						],
					}),
					"tern",
				),
			"and this machine's node lists none that does",
		],
	])("moves nothing, and says so once, where %s", async (_, env, why) => {
		const { entries } = await startSession(await env(), {
			isIdle: () => true,
		});
		await vi.waitFor(() => expect(published()?.[0]).toBe("7M6JKG"));

		const word = told();
		const again = told();
		await vi.waitFor(() =>
			expect(markedRead("7M6JKG"), "both were read").toBe(again.id),
		);

		expect(published(), "its signature moved on a name alone").toEqual([
			"7M6JKG",
			"24B025FE",
		]);
		expect(
			entries.filter(
				(one) => one.type === HELD_ELSEWHERE || one.type === UNVOUCHED,
			),
			"what it left unmoved went unsaid, or was said twice",
		).toEqual([
			{
				type: UNVOUCHED,
				data: {
					id: word.id,
					from: "mycelium@osprey",
					why: expect.stringContaining(
						`Left signing as 7M6JKG: a line signed mycelium@osprey says a session on another machine answers to 7M6JKG, ${why}.`,
					),
				},
			},
		]);
	});
});

describe("lines that a session elsewhere holds this one's address, heard together", () => {
	it("cost its node one listing of its sessions, however many they are", async () => {
		const asks: unknown[] = [];
		const env = onMachine(await daemon({ sessions: [own], asks }), "osprey");
		// Laid before it starts, so its catch-up hears them as one.
		const words = [told(), told(), told()];
		const { entries } = await startSession(env, { isIdle: () => true });

		await vi.waitFor(() =>
			expect(markedRead("7M6JKG"), "each was read").toBe(words.at(-1)?.id),
		);

		expect(
			entries.filter((one) => one.type === UNVOUCHED),
			"what it left unmoved went unsaid",
		).toHaveLength(1);
		expect(
			asks.filter((ask) => ask === "Sessions"),
			"its node was asked once a line",
		).toHaveLength(1);
	});
});

// A worker's node holds no session of another machine and takes no ask
// of who answers to an address, and the line is said only to a session
// on a worker. Left unheeded there, a lane whose quest's cell runs on
// another machine would be heard by nobody.
describe("a line that a session elsewhere holds this one's address, on a worker", () => {
	const onAWorker = (env = noNode()): NodeJS.ProcessEnv => ({
		...env,
		MYCELIUM_WORKER_SOCKET: join(dir, "worker.sock"),
	});
	/** A worker's node that takes a presence and tells nothing. */
	const quiet = () =>
		node((asked) => {
			if ("Presence" in asked) return ['{"Ok":"Present"}'];
			if ("Watch" in asked) {
				return ['{"Ok":"Watching"}', '{"MessagesChanged":{"messages":[]}}'];
			}
			return ['{"Err":"not asked of a worker"}'];
		});

	it("signs as its session, and says in its log that this rests on the name alone", async () => {
		await quiet();
		const { entries } = await startSession(onAWorker(), {
			isIdle: () => true,
		});
		await vi.waitFor(() => expect(published()?.[0]).toBe("7M6JKG"));

		const word = told();

		await vi.waitFor(() => expect(published()).toEqual(["24B025FE", "7M6JKG"]));
		expect(entries.filter((one) => one.type === HELD_ELSEWHERE)).toEqual([
			{
				type: HELD_ELSEWHERE,
				data: expect.objectContaining({
					address: "7M6JKG",
					id: word.id,
					from: "mycelium@osprey",
					why: expect.stringContaining(
						"a line signed mycelium@osprey says a session on another machine answers to 7M6JKG, which rests on that name alone, since a worker's node can't be asked who does, so this session signs as 24B025FE",
					),
				}),
			},
		]);
	});

	// The path a node's own socket has at home is the lanes' account's to
	// bind on a worker, so what lists sessions there is no node.
	it("signs as its session whatever lists its sessions at a node's daemon path, which it never asks", async () => {
		await quiet();
		const asks: unknown[] = [];
		await startSession(
			onAWorker(onMachine(await daemon({ sessions: [own], asks }), "osprey")),
			{ isIdle: () => true },
		);
		await vi.waitFor(() => expect(published()?.[0]).toBe("7M6JKG"));

		told();

		await vi.waitFor(() => expect(published()).toEqual(["24B025FE", "7M6JKG"]));
		expect(asks, "it asked what answers at a node's daemon path").not.toContain(
			"Sessions",
		);
	});
});
