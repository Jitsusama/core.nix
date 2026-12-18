/**
 * A session whose start said why it stays on its machine says so in
 * its presence, from the word its starter left in its environment or
 * the one its seed carried, and is told what came of it: taken, or not
 * taken on a cloud machine or where the machine has its most.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import {
	STAYS_MISSHAPEN,
	STAYS_TOLD,
	stayingHere,
} from "../../../extensions/mesh-workflow/peer/stays-at-start.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import {
	MOST_STAYING,
	STAYS_VARIABLE,
	type Stays,
	sayStaysGiven,
	staysHandedOn,
} from "../../../lib/mesh/presence-stays.ts";
import {
	fixture,
	noNode,
	ownPresence,
	session,
	startSession,
} from "./support/mesh.ts";

const WHY = "it asks root of the cloud machines by a key kept here";

/** An environment on a machine a node named osprey, with `over` laid on. */
const onOsprey = (over: NodeJS.ProcessEnv = {}): NodeJS.ProcessEnv => {
	const state = join(fixture.root, "state");
	mkdirSync(join(state, "mycelium"), { recursive: true });
	writeFileSync(join(state, "mycelium", "machine"), "osprey\n");
	return { ...noNode(), XDG_STATE_HOME: state, ...over };
};

/** The same, with the word a cell's spawn leaves for the pi it starts. */
const startedToStay = (over: NodeJS.ProcessEnv = {}) =>
	onOsprey({ ...staysHandedOn(WHY, "7M6JKG"), ...over });

/** Another live session here whose presence says it stays by `stays`. */
const staysBeside = (
	address: string,
	stays: Omit<Stays, "at">,
	over: { machine?: string; ended?: string } = {},
) =>
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session: `s-${address}`,
		addresses: [address],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: new Date().toISOString(),
		stays: { ...stays, at: "2026-12-18T08:00:00.000Z" },
		...over,
	});

/** What the session was told of its start's word, each as it was sent. */
const toldIn = (sent: Awaited<ReturnType<typeof startSession>>["sent"]) =>
	sent.filter((one) => one.message.customType === STAYS_TOLD);

describe("a session whose starter left it a word that it stays", () => {
	it("says the word, and leaves none for what it starts", async () => {
		const env = startedToStay();

		await startSession(env);

		expect(ownPresence()?.stays).toEqual({
			why: WHY,
			by: "7M6JKG",
			at: expect.any(String),
		});
		expect(env).not.toHaveProperty(STAYS_VARIABLE);
	});

	it("is told once that it stays, steered into its own conversation", async () => {
		const { sent, reload } = await startSession(startedToStay());

		await reload();

		const told = toldIn(sent);
		expect(told).toHaveLength(1);
		expect(told[0]?.message.content).toContain("This session stays on osprey");
		expect(told[0]?.message.content).toContain(`by 7M6JKG, and why (${WHY})`);
		expect(told[0]?.options).toEqual({ deliverAs: "steer" });
	});

	it("says the word still after a reload, which finds none in its environment", async () => {
		const { reload } = await startSession(startedToStay());
		const first = ownPresence()?.stays;

		await reload();

		expect(ownPresence()?.stays).toEqual(first);
	});

	it("takes the word where fewer than the machine's most stay so", async () => {
		for (let at = 1; at < MOST_STAYING; at++) {
			staysBeside(`STAY0${at}`, { why: "a terminal is joined to it" });
		}

		await startSession(startedToStay());

		expect(ownPresence()?.stays?.why).toBe(WHY);
	});

	it("says nothing where the machine has its most, and is told who to tell", async () => {
		for (let at = 0; at < MOST_STAYING; at++) {
			staysBeside(`STAY0${at}`, { why: "the key is here", by: "WHERRY" });
		}

		const { sent } = await startSession(startedToStay());

		expect(ownPresence()).not.toHaveProperty("stays");
		const [told] = toldIn(sent);
		expect(told?.message.content).toContain("was not taken");
		expect(told?.message.content).toContain(
			`osprey already has ${MOST_STAYING} sessions`,
		);
		expect(told?.message.content).toContain("STAY00 (WHERRY: the key is here)");
		expect(told?.message.content).toContain("Tell 7M6JKG now");
	});

	it("stays untaken through a reload, though one beside it has ended since", async () => {
		for (let at = 0; at < MOST_STAYING; at++) {
			staysBeside(`STAY0${at}`, { why: "the key is here", by: "WHERRY" });
		}
		const { sent, reload } = await startSession(startedToStay());
		staysBeside(
			"STAY00",
			{ why: "the key is here" },
			{ ended: "2026-12-18T09:00:00.000Z" },
		);

		await reload();

		expect(ownPresence()).not.toHaveProperty("stays");
		expect(toldIn(sent)).toHaveLength(1);
	});

	it("says nothing on a cloud machine, and is told the word was not taken there", async () => {
		const { sent } = await startSession(
			startedToStay({
				MYCELIUM_WORKER_SOCKET: join(fixture.root, "worker.sock"),
			}),
		);

		expect(ownPresence()).not.toHaveProperty("stays");
		expect(toldIn(sent)[0]?.message.content).toContain(
			"osprey is a cloud machine",
		);
	});

	it("notes it in its log where no message can be sent", async () => {
		fixture.unsent = (message) => message.customType === STAYS_TOLD;

		const { entries } = await startSession(startedToStay());

		expect(ownPresence()?.stays?.why).toBe(WHY);
		expect(entries.filter((one) => one.type === STAYS_TOLD)).toEqual([
			{
				type: STAYS_TOLD,
				data: {
					content: expect.stringContaining("This session stays on osprey"),
				},
			},
		]);
		fixture.unsent = undefined;
	});
});

describe("a session whose seed said it stays", () => {
	const seeded = { why: WHY, by: "5GV2AH" };

	it("says the word read before its peer is made", async () => {
		const { sent } = await startSession(
			onOsprey(),
			{},
			[],
			undefined,
			undefined,
			(emit) => sayStaysGiven({ emit }, session, seeded),
		);

		expect(ownPresence()?.stays).toMatchObject(seeded);
		expect(toldIn(sent)).toHaveLength(1);
	});

	it("says the word read after its peer is made, at once", async () => {
		const { emit, sent } = await startSession(onOsprey());
		expect(ownPresence(), "before the word").not.toHaveProperty("stays");

		sayStaysGiven({ emit }, session, seeded);

		expect(ownPresence()?.stays).toMatchObject(seeded);
		expect(toldIn(sent)).toHaveLength(1);
	});

	it("is told nothing again when a start made again hands the same seed", async () => {
		const { emit, sent, reload } = await startSession(onOsprey());
		sayStaysGiven({ emit }, session, seeded);
		const first = ownPresence()?.stays;

		await reload();
		sayStaysGiven({ emit }, session, seeded);

		expect(ownPresence()?.stays).toEqual(first);
		expect(toldIn(sent)).toHaveLength(1);
	});

	it("heeds no word said of another session", async () => {
		const { emit, sent } = await startSession(onOsprey());

		sayStaysGiven({ emit }, "02b26a4b-3366-7574-8a1a-b0b735c136ff", seeded);

		expect(ownPresence()).not.toHaveProperty("stays");
		expect(toldIn(sent)).toEqual([]);
	});

	it("heeds no word out of shape", async () => {
		const { emit } = await startSession(onOsprey());

		emit("mesh-stays-given", { session, given: { why: "..." } });

		expect(ownPresence()).not.toHaveProperty("stays");
	});
});

describe("a session whose start gave no word", () => {
	it("says nothing of staying, and is told nothing", async () => {
		const { sent } = await startSession(onOsprey());

		expect(ownPresence()).toBeDefined();
		expect(ownPresence()).not.toHaveProperty("stays");
		expect(toldIn(sent)).toEqual([]);
	});

	it("says nothing for a word out of shape, and notes it once in its log", async () => {
		const env = onOsprey({ [STAYS_VARIABLE]: "it stays" });
		const { entries, reload } = await startSession(env);

		await reload();

		expect(ownPresence()).not.toHaveProperty("stays");
		expect(env).not.toHaveProperty(STAYS_VARIABLE);
		expect(entries.filter((one) => one.type === STAYS_MISSHAPEN)).toEqual([
			{ type: STAYS_MISSHAPEN, data: { said: "it stays" } },
		]);
	});
});

describe("the sessions that stay on a machine by a start's word", () => {
	const one = (over: Record<string, unknown>) => ({
		session: "s-1",
		addresses: ["WHERRY"],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: "2026-12-18T08:00:00.000Z",
		stays: { why: "the key is here", at: "2026-12-18T08:00:00.000Z" },
		...over,
	});

	it("are the live ones here that say such a word, by their address", () => {
		expect(stayingHere([one({})], session)).toEqual([
			{
				why: "the key is here",
				at: "2026-12-18T08:00:00.000Z",
				address: "WHERRY",
			},
		]);
	});

	it.each([
		["the session asking", { session }],
		["one a node says is on another machine", { machine: "kestrel" }],
		["one that has ended", { ended: "2026-12-18T08:30:00.000Z" }],
		["one that says no word", { stays: undefined }],
	])("leave out %s", (_, over) => {
		expect(stayingHere([one(over)], session)).toEqual([]);
	});
});
