/**
 * A session whose start said why it stays on its machine says so in
 * its presence, from the word its starter left in its environment,
 * the one its seed carried or the one its own log kept, and is told
 * what came of it: taken, or not taken on a cloud machine or where
 * the machine has its most.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	STAYS_MISSHAPEN,
	STAYS_TOLD,
	stayingHere,
} from "../../../extensions/mesh-workflow/peer/stays-at-start.ts";
import { everyRealmsDir } from "../../../lib/internal/paths.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import {
	MOST_STAYING,
	STAYS_VARIABLE,
	type Stays,
	sayStaysGiven,
	staysHandedOn,
} from "../../../lib/mesh/presence-stays.ts";
import { STAYS_KEPT } from "../../../lib/mesh/stays-kept.ts";
import { until } from "../../support/until.ts";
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

/** What else a presence beside this session's says of itself. */
interface Beside {
	machine?: string;
	ended?: string;
	/** The process the machine names for it, where it names one. */
	owner?: { pid: number; startedAt: number };
	/** The folder of the realm it is of, where not this session's. */
	realm?: string;
}

/**
 * A process the machine no longer runs: this one's pid with a start
 * it never had, as a pid a new process came to wear reads.
 */
const GONE = { pid: process.pid, startedAt: 1 };

/** Another session here whose presence says it stays by `stays`. */
const staysBeside = (
	address: string,
	stays: Omit<Stays, "at">,
	{ realm, ...over }: Beside = {},
) =>
	createPresences(join(realm ?? fixture.paths.mesh, "presence")).publish({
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

/** As many beside it as a machine takes, less `fewer`. */
const mostBeside = (fewer = 0) => {
	for (let at = 0; at < MOST_STAYING - fewer; at++) {
		staysBeside(`STAY0${at}`, { why: "the key is here", by: "WHERRY" });
	}
};

/** Where another realm of this machine keeps its mesh. */
const otherRealm = () =>
	join(
		dirname(everyRealmsDir("state", "mesh-workflow")[0] ?? ""),
		"realms",
		"elsewhere",
		"mesh-workflow",
	);

/** What the session was told of its start's word, each as it was sent. */
const toldIn = (sent: Awaited<ReturnType<typeof startSession>>["sent"]) =>
	sent.filter((one) => one.message.customType === STAYS_TOLD);

/** Wait for the machine's answer on who stays, which settles the word. */
const taken = () =>
	until(
		"its presence to say it stays",
		() => ownPresence()?.stays?.why === WHY,
	);

/** Wait for the session to be told what came of its word. */
const told = (sent: Awaited<ReturnType<typeof startSession>>["sent"]) =>
	until("it to be told of its word", () => toldIn(sent).length > 0);

/** The word as this session's log kept it on `machine`, at 08:30. */
const KEPT_AT = "2026-12-18T08:30:00.000Z";
const keptOn = (machine: string, of: string = session) => ({
	type: "custom",
	customType: STAYS_KEPT,
	data: {
		session: of,
		machine,
		stays: { why: WHY, by: "7M6JKG", at: KEPT_AT },
	},
});

afterEach(() => rmSync(otherRealm(), { recursive: true, force: true }));

describe("a session whose starter left it a word that it stays", () => {
	it("says the word, and leaves none for what it starts", async () => {
		const env = startedToStay();

		await startSession(env);
		await taken();

		expect(ownPresence()?.stays).toEqual({
			why: WHY,
			by: "7M6JKG",
			at: expect.any(String),
		});
		expect(env).not.toHaveProperty(STAYS_VARIABLE);
	});

	it("is told once that it stays, steered into its own conversation", async () => {
		const { sent, reload } = await startSession(startedToStay());
		await taken();

		await reload();

		const all = toldIn(sent);
		expect(all).toHaveLength(1);
		expect(all[0]?.message.content).toContain("This session stays on osprey");
		expect(all[0]?.message.content).toContain(`by 7M6JKG, and why (${WHY})`);
		expect(all[0]?.options).toEqual({ deliverAs: "steer" });
	});

	it("says the word still after a reload, which finds none in its environment", async () => {
		const { reload } = await startSession(startedToStay());
		await taken();
		const first = ownPresence()?.stays;

		await reload();

		expect(ownPresence()?.stays).toEqual(first);
	});

	it("says the word after a reload made before the machine answered who stays", async () => {
		const { sent, reload } = await startSession(startedToStay());

		await reload();
		await taken();

		expect(toldIn(sent)).toHaveLength(1);
	});

	it("keeps the word it took in its log, with its machine", async () => {
		const { entries } = await startSession(startedToStay());
		await taken();

		expect(entries.filter((one) => one.type === STAYS_KEPT)).toEqual([
			{
				type: STAYS_KEPT,
				data: { session, machine: "osprey", stays: ownPresence()?.stays },
			},
		]);
	});

	it("takes the word where fewer than the machine's most stay so", async () => {
		mostBeside(1);

		await startSession(startedToStay());
		await taken();

		expect(ownPresence()?.stays?.why).toBe(WHY);
	});

	it("says nothing where the machine has its most, and is told who to tell", async () => {
		mostBeside();

		const { sent, entries } = await startSession(startedToStay());
		await told(sent);

		expect(ownPresence()).not.toHaveProperty("stays");
		const [said] = toldIn(sent);
		expect(said?.message.content).toContain("was not taken");
		expect(said?.message.content).toContain(
			`osprey already has ${MOST_STAYING} sessions`,
		);
		expect(said?.message.content).toContain(
			"STAY00 (by WHERRY, a why of 15 characters)",
		);
		expect(said?.message.content).not.toContain("the key is here");
		expect(said?.message.content).toContain("Tell 7M6JKG now");
		expect(
			entries.filter((one) => one.type === STAYS_KEPT),
			"a word never taken is kept nowhere",
		).toEqual([]);
	});

	it.each([
		["whose process is gone", { owner: GONE }],
		["that has ended", { ended: "2026-12-18T09:00:00.000Z" }],
		["a node says is on another machine", { machine: "kestrel" }],
	])("counts out one beside it %s", async (_, over) => {
		mostBeside(1);
		staysBeside("STAY09", { why: "the key is here" }, over);

		await startSession(startedToStay());
		await taken();

		expect(ownPresence()?.stays?.why).toBe(WHY);
	});

	it.each<[string, () => Beside]>([
		["whose process the machine doesn't name", () => ({})],
		["of another realm on the machine", () => ({ realm: otherRealm() })],
	])("counts one beside it %s", async (_, over) => {
		mostBeside(1);
		staysBeside("STAY09", { why: "the key is here" }, over());

		const { sent } = await startSession(startedToStay());
		await told(sent);

		expect(ownPresence()).not.toHaveProperty("stays");
		expect(toldIn(sent)[0]?.message.content).toContain("STAY09");
	});

	it("stays untaken through a reload, though one beside it has ended since", async () => {
		mostBeside();
		const { sent, reload } = await startSession(startedToStay());
		await told(sent);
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
		await taken();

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

	it("is told a word not taken at its next start, where it couldn't be told at this one", async () => {
		mostBeside();
		let asked = 0;
		fixture.unsent = (message) => {
			if (message.customType === STAYS_TOLD) asked += 1;
			return message.customType === STAYS_TOLD;
		};
		const { sent, reload } = await startSession(startedToStay());
		await until("it to be judged", () => asked > 0);
		fixture.unsent = undefined;

		await reload();
		await told(sent);

		expect(toldIn(sent)[0]?.message.content).toContain("Tell 7M6JKG now");
		expect(ownPresence()).not.toHaveProperty("stays");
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
		await taken();

		expect(ownPresence()?.stays).toMatchObject(seeded);
		expect(toldIn(sent)).toHaveLength(1);
	});

	it("says the word read after its peer is made", async () => {
		const { emit, sent } = await startSession(onOsprey());
		expect(ownPresence(), "before the word").not.toHaveProperty("stays");

		sayStaysGiven({ emit }, session, seeded);
		await taken();

		expect(ownPresence()?.stays).toMatchObject(seeded);
		expect(toldIn(sent)).toHaveLength(1);
	});

	it("is told nothing again when a start made again hands the same seed", async () => {
		const { emit, sent, reload } = await startSession(onOsprey());
		sayStaysGiven({ emit }, session, seeded);
		await taken();
		const first = ownPresence()?.stays;

		await reload();
		sayStaysGiven({ emit }, session, seeded);

		expect(ownPresence()?.stays).toEqual(first);
		expect(toldIn(sent)).toHaveLength(1);
	});

	it("is judged and told once where it wasn't taken, though a start made again hands the same seed", async () => {
		mostBeside();
		const { emit, sent, reload } = await startSession(onOsprey());
		sayStaysGiven({ emit }, session, seeded);
		await told(sent);
		staysBeside(
			"STAY00",
			{ why: "the key is here" },
			{ ended: "2026-12-18T09:00:00.000Z" },
		);

		await reload();
		sayStaysGiven({ emit }, session, seeded);

		expect(ownPresence()).not.toHaveProperty("stays");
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

describe("a session whose log kept the word it took", () => {
	it("takes it up again as it first took it, told nothing, where no presence of it is left", async () => {
		mostBeside(1);

		const { sent, entries } = await startSession(onOsprey(), {}, [
			keptOn("osprey"),
		]);
		await taken();

		expect(ownPresence()?.stays).toEqual({
			why: WHY,
			by: "7M6JKG",
			at: KEPT_AT,
		});
		expect(toldIn(sent)).toEqual([]);
		expect(
			entries.filter((one) => one.type === STAYS_KEPT),
			"its log says so already",
		).toEqual([]);
	});

	it("takes it up again as it first took it where its holder hands the same word each run", async () => {
		const { sent } = await startSession(startedToStay(), {}, [
			keptOn("osprey"),
		]);
		await taken();

		expect(ownPresence()?.stays?.at).toBe(KEPT_AT);
		expect(toldIn(sent)).toEqual([]);
	});

	it("stays no more where the machine has its most by then, and is told so", async () => {
		mostBeside();

		const { sent, entries } = await startSession(onOsprey(), {}, [
			keptOn("osprey"),
		]);
		await told(sent);

		expect(ownPresence()).not.toHaveProperty("stays");
		const [said] = toldIn(sent);
		expect(said?.message.content).toContain("no place left for it");
		expect(said?.message.content).toContain("Tell 7M6JKG now");
		expect(entries.filter((one) => one.type === STAYS_KEPT)).toEqual([
			{
				type: STAYS_KEPT,
				data: { session, machine: "osprey", stays: null },
			},
		]);
	});

	it.each([
		["another machine kept it", [keptOn("kestrel")]],
		[
			"another session's log kept it, as a fork holds its parent's",
			[keptOn("osprey", "02b26a4b-3366-7574-8a1a-b0b735c136ff")],
		],
		[
			"it has let the word go since",
			[
				keptOn("osprey"),
				{
					type: "custom",
					customType: STAYS_KEPT,
					data: { session, machine: "osprey", stays: null },
				},
			],
		],
	])("says nothing where %s", async (_, branch) => {
		const { sent } = await startSession(onOsprey(), {}, branch);

		expect(ownPresence()).toBeDefined();
		expect(ownPresence()).not.toHaveProperty("stays");
		expect(toldIn(sent)).toEqual([]);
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

describe("the sessions whose presence says they stay on a machine", () => {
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

	it("are those here that say such a word, by their address", () => {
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
