/**
 * A session's load: counted as the mesh hands it messages, said in its
 * presence, shed once its hour has no room, and told to whoever would
 * send it more.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { GLANCE } from "../../../extensions/mesh-workflow/delivery.ts";
import { REPOSITORY_NEWS } from "../../../lib/mesh/attention.ts";
import { NO_ROOM } from "../../../lib/mesh/damping.ts";
import {
	type LoadMark,
	MOST_UNASKED_AN_HOUR,
	saidWith,
} from "../../../lib/mesh/load.ts";
import { SHED } from "../../../lib/mesh/load-log.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import { PUT_TO_MOST } from "../../../lib/mesh/message.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import {
	fixture,
	fromElsewhere,
	ownPresence,
	send,
	startSession,
} from "./support/mesh.ts";

/** Senders enough that none spends its own hour's news (damping.ts). */
const SENDERS = ["WCJQSG", "P9R1KI", "LUQ49E", "2AF2DH"];

/** News to everyone, from each sender in turn, each handed over alone. */
async function news(
	count: number,
	sent: readonly unknown[],
): Promise<Message[]> {
	const before = sent.length;
	const told: Message[] = [];
	for (let n = 0; n < count; n += 1) {
		told.push(
			fromElsewhere({
				from: SENDERS[n % SENDERS.length] as string,
				text: `main moved ${n}`,
			}),
		);
		await vi.waitFor(() => expect(sent).toHaveLength(before + n + 1));
	}
	return told;
}

/** Another cell's presence, saying the load these marks add up to. */
function cell(
	session: string,
	address: string,
	worksOn: string,
	marks: readonly LoadMark[] = [],
	groups: readonly string[] = ["#harness"],
): void {
	const load = marks.reduce<ReturnType<typeof saidWith> | undefined>(
		saidWith,
		undefined,
	);
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session,
		addresses: [address],
		groups: [...groups],
		worksOn,
		owns: [],
		busy: true,
		...(load ? { load } : {}),
		at: new Date().toISOString(),
	});
}

/**
 * An hour that has taken all it takes of what a cell had not asked for,
 * or `heard` of it.
 */
function full(heard = MOST_UNASKED_AN_HOUR): LoadMark[] {
	return [
		{
			kind: "handed",
			at: Date.now(),
			heard,
			awaited: 0,
			beside: 0,
			glanced: 0,
			asked: false,
		},
	];
}

describe("a session's load", () => {
	it("is counted as messages are handed over, and said in its presence", async () => {
		const { sent, fire } = await startSession({}, { isIdle: () => false });

		const [first] = await news(3, sent);
		fromElsewhere({ to: ["@7M6JKG"], text: "the list you need" });
		await vi.waitFor(() => expect(sent).toHaveLength(4));
		// Said with the next presence written, as a run's start writes one.
		await fire("agent_start");
		await fire("turn_start", { turnIndex: 0, timestamp: Date.now() });
		await fire("agent_end");

		expect(ownPresence()?.load?.now).toMatchObject({
			heard: 4,
			beside: 3,
			runs: 1,
			byOthers: 0,
			calls: 1,
		});
		expect(sent[0]?.message.details).toMatchObject({ beside: [first?.id] });
		expect(sent[3]?.message.details).not.toHaveProperty("beside");
	});

	it("lays no presence again for a message heard that crosses nothing", async () => {
		const { sent, fire } = await startSession({}, { isIdle: () => false });
		// Its first word of a load is said at once.
		await news(2, sent);
		await vi.waitFor(() => expect(ownPresence()?.load).toBeDefined());
		const laid = ownPresence()?.at;

		for (const from of SENDERS.slice(2)) {
			const before = sent.length;
			fromElsewhere({ from, text: `main moved for ${from}` });
			await vi.waitFor(() => expect(sent).toHaveLength(before + 1));
		}
		fromElsewhere({ to: ["@7M6JKG"], text: "the list you need" });
		await vi.waitFor(() => expect(sent).toHaveLength(5));

		expect(ownPresence()).toMatchObject({
			at: laid,
			load: { now: { heard: 1 } },
		});
		// Laid for another reason, the record says the count as last told,
		// so a step or a footer moves no load in it.
		await fire("agent_start");
		expect(ownPresence()?.at).not.toBe(laid);
		expect(ownPresence()?.load?.now.heard).toBe(1);
		// A run's end says it as it stands, in the record that end lays.
		await fire("agent_end");
		expect(ownPresence()?.load?.now.heard).toBe(5);
	});

	it("glances at news that bears on nothing it holds once its hour has no room", async () => {
		const { sent, entries } = await startSession({}, { isIdle: () => false });
		await news(MOST_UNASKED_AN_HOUR, sent);

		const spared = fromElsewhere({ from: "J6OCG0", text: "main moved again" });
		const put = fromElsewhere({ to: ["@7M6JKG"], text: "the list you need" });

		await vi.waitFor(() =>
			expect(sent.at(-1)?.message.content).toContain(put.text),
		);
		expect(sent).toHaveLength(MOST_UNASKED_AN_HOUR + 1);
		expect(entries.find((entry) => entry.type === GLANCE)?.data).toMatchObject({
			message: { id: spared.id },
			why: expect.stringContaining(NO_ROOM),
		});
		expect(entries.find((entry) => entry.type === SHED)?.data).toEqual({
			shed: [spared.id],
		});
		await vi.waitFor(() =>
			expect(ownPresence()?.load?.now).toMatchObject({
				heard: MOST_UNASKED_AN_HOUR + 1,
				shed: 1,
			}),
		);
	});

	it("glances at news to its repository's group that names nothing it holds, with room to spare", async () => {
		// Its folder is a checkout of widgets, so it owns the name and hears the network.
		mkdirSync(join(fixture.root, ".git"));
		writeFileSync(
			join(fixture.root, ".git", "config"),
			'[remote "origin"]\n\turl = https://example.com/acme/widgets.git\n',
		);
		const { sent, entries } = await startSession({}, { isIdle: () => false });
		expect(ownPresence()?.owns).toContain("widgets");

		const landed = fromElsewhere({
			from: "J6OCG0",
			to: ["#repo/widgets"],
			text: "widgets#12 is on main now, Count the Widgets Twice: rebase over it.",
		});
		const mine = fromElsewhere({
			from: "LUQ49E",
			to: ["#repo/widgets"],
			text: "widgets#13 moved what 7M6JKG is changing",
		});

		await vi.waitFor(() =>
			expect(sent.at(-1)?.message.content).toContain(mine.text),
		);
		// One line from the first, so nothing is shed for want of room.
		expect(sent).toHaveLength(1);
		expect(entries.find((entry) => entry.type === GLANCE)?.data).toMatchObject({
			message: { id: landed.id },
			why: REPOSITORY_NEWS,
		});
		expect(
			entries.some((entry) => entry.type === SHED),
			"a line for want of room",
		).toBe(false);
		await vi.waitFor(() =>
			expect(ownPresence()?.load?.now).toMatchObject({
				heard: 1,
				beside: 0,
				glanced: 1,
			}),
		);
	});

	it("says in its presence at once that its hour is over a bar", async () => {
		const { sent } = await startSession({}, { isIdle: () => false });
		const addressed = (n: number): Partial<Message> => ({
			from: SENDERS[n % SENDERS.length] as string,
			to: ["@7M6JKG"],
			text: `yours ${n}`,
		});

		for (let n = 0; n <= MOST_UNASKED_AN_HOUR; n += 1) {
			fromElsewhere(addressed(n));
			await vi.waitFor(() => expect(sent).toHaveLength(n + 1));
		}

		// Its own work is never shed: it is handed over, and the bar said.
		expect(ownPresence()?.load?.now.heard).toBe(MOST_UNASKED_AN_HOUR + 1);
	});
});

describe("a sender of news", () => {
	it("is told which cells it reaches have no room for it", async () => {
		const { tools } = await startSession();
		cell("s-kestrel", "KESTRL", "the gate's queue", full());
		cell("s-osprey", "OSPREY", "a room's disk");

		const answer = await send(tools, "#harness", "fyi", "main moved");

		expect(answer).toContain(
			"KESTRL is past what its hour takes of news, so this reaches it as one line unless its words bear on what it holds",
		);
		expect(answer).toContain("mesh_send to: need");
		expect(answer).not.toContain("OSPREY is past");
	});

	it("is told that news to a repository's group alone is one line to each cell it names nothing of", async () => {
		const { tools } = await startSession();
		cell("s-kestrel", "KESTRL", "the gate's queue", full(), ["#repo/widgets"]);
		cell("s-osprey", "OSPREY", "a room's disk", [], ["#repo/widgets"]);
		cell("s-skiff", "SKIFFA", "the widgets' count", [], ["#repo/widgets"]);

		const answer = await send(
			tools,
			"#repo/widgets, SKIFFA",
			"fyi",
			"widgets#12 is on main now",
		);

		expect(answer).toContain(
			`It goes to a repository's group and no other, so the 2 peers it reaches there read it as one line unless its words bear on what they hold. Put it by address to those whose work it changes, at most ${PUT_TO_MOST}, and they read it whole`,
		);
		// Said once: a full cell among them is a line as the rest are.
		expect(answer).not.toContain("past what its hour takes");
	});

	it("is told nothing of room for what it puts to a cell by address", async () => {
		const { tools } = await startSession();
		cell("s-kestrel", "KESTRL", "the gate's queue", full());

		const answer = await send(tools, "KESTRL", "fyi", "your gate is green");

		expect(answer).not.toContain("past what its hour takes");
		expect(answer).not.toContain("than lets a cell work");
	});

	it("is told that a cell it puts news to by address is past what lets it work", async () => {
		const { tools } = await startSession();
		cell(
			"s-kestrel",
			"KESTRL",
			"the gate's queue",
			full(MOST_UNASKED_AN_HOUR + 1),
		);
		cell("s-osprey", "OSPREY", "a room's disk");

		const answer = await send(
			tools,
			"KESTRL, OSPREY",
			"fyi",
			"your gate is green",
		);

		expect(answer).toContain(
			"KESTRL has been sent more this hour than lets a cell work. Put to it by address, this is still read whole: send it only what changes what it does.",
		);
		expect(answer).not.toContain("OSPREY has");
	});

	it("is shown what each address holds where it names more than news is put to", async () => {
		const { tools } = await startSession();
		const names = ["KESTRL", "OSPREY", "SKIFFA", "TERNAA", "HERONA", "EGRETA"];
		for (const name of names) {
			cell(`s-${name}`, name, `the work of ${name.toLowerCase()}`);
		}
		expect(names.length).toBeGreaterThan(PUT_TO_MOST);

		const answer = await send(tools, names.join(", "), "fyi", "main moved");

		expect(answer).toContain(
			`It names ${names.length} addresses, more than the ${PUT_TO_MOST} that news is put to`,
		);
		expect(answer).toContain("KESTRL: the work of kestrl; OSPREY: the work of");
		expect(answer).toContain("Name only those it is for");
	});
});
