/**
 * A session's own reading, driven through the strip's tool: said after
 * the answer to a call that says a landing and nowhere else, only
 * where a count moved since the one before, kept as a line of the
 * machine's record and as an entry of the session's log, and written
 * to the record again where a session starts on a machine that holds
 * no line of its last. What its quest spent is said with it where the
 * ledger's keeper answers in time, and left out where it doesn't. A
 * landing is said as reached by what the builds of the person's
 * machines are kept as holding, and a host is asked of what isn't
 * kept without the call waiting on it.
 */

import {
	appendFileSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import standingWidget from "../../../extensions/standing-widget/index.ts";
import {
	type LandingPlaces,
	OWN_READING_ENTRY,
	readingAtLanding,
} from "../../../extensions/standing-widget/reading.ts";
import {
	isOwnOnMeshAsk,
	OWN_ON_MESH_ASK,
} from "../../../lib/internal/session/own-on-mesh.ts";
import {
	isQuestSpentAsk,
	QUEST_SPENT_ASK,
} from "../../../lib/internal/session/quest-spent.ts";
import type { BuiltFrom } from "../../../lib/mesh/built-from.ts";
import { keepProposed } from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import { keepOfCommit } from "../../../lib/mesh/looks/trunk-held.ts";
import {
	keepReading,
	type ReadingLine,
} from "../../../lib/mesh/own-reading.ts";
import { addWaiting } from "../../../lib/mesh/waiting.ts";
import { seedQuest, useQuestsRoot } from "../../core/quest/support/quests.ts";
import { plainTheme } from "../../lib/ui/fake-theme.ts";

type Handler = (event: unknown, ctx: unknown) => unknown;

const SESSION = "the-session";
const QUEST = "QEST-20261215-ABC123";
const NOON = Date.parse("2026-12-15T12:00:00Z");
const DAY = 24 * 60 * 60_000;
const HEADER =
	"[Automated message, no human input: a reading of this session's own record. It asks nothing and nobody wrote it.]";

const questState = useQuestsRoot();
let base: string;
let places: LandingPlaces;
/** What the mesh answers of the session, or nothing where no mesh is loaded. */
let mesh: { cell: string; unanswered: string[]; waits: number } | undefined;
/** What the ledger's keeper answers of a quest's spend, or nothing where none is loaded. */
let ledger: ((quest: string, since: number) => Promise<unknown>) | undefined;
/** The machines the node says a build of, or nothing where no node answers. */
let built: Promise<readonly BuiltFrom[] | undefined>;
/** What `gh` answers a host's ask with; each ask it was run with. */
let gh: (args: readonly string[]) => Promise<string | undefined>;
let ghAsked: (readonly string[])[];

/** A bus on which the mesh and the ledger's keeper answer as the case set them. */
function answered(channel: string, data: unknown): void {
	if (channel === QUEST_SPENT_ASK && isQuestSpentAsk(data) && ledger) {
		data.spent = ledger(data.quest, data.since);
	}
	if (channel !== OWN_ON_MESH_ASK || !isOwnOnMeshAsk(data)) return;
	if (mesh === undefined || data.session !== SESSION) return;
	data.cell = mesh.cell;
	data.unanswered = [...mesh.unanswered];
	data.waits = mesh.waits;
}

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "reading-wiring-"));
	mesh = { cell: "HRDLLP", unanswered: [], waits: 0 };
	ledger = undefined;
	built = Promise.resolve(undefined);
	gh = async () => undefined;
	ghAsked = [];
	places = {
		readings: join(base, "readings"),
		ownChanges: join(base, "own-changes"),
		waiting: join(base, "waiting"),
		trunkHeld: join(base, "trunk-held"),
		built: () => built,
		gh: (args) => {
			ghAsked.push(args);
			return gh(args);
		},
		questOf: async () => QUEST,
		questsOf: async () => questState().questsRoot,
	};
	seedQuest(questState(), "Calm Water", {
		id: QUEST,
		_extra: { asker: "person" },
	});
	vi.useFakeTimers({ toFake: ["Date"] });
	vi.setSystemTime(NOON);
});
afterEach(() => {
	vi.useRealTimers();
	rmSync(base, { recursive: true, force: true });
});

/** One more thing the quest has waiting on the person. */
function waitsOnPerson(id: string): void {
	addWaiting(places.waiting, {
		id,
		title: "Press the button",
		why: "only a hand can",
		minutes: 1,
		window: null,
		quest: QUEST,
		ready: true,
		doneWhen: { by: "person" },
	});
}

/** Every line the machine's record of readings holds, oldest file first. */
function recorded(): ReadingLine[] {
	let files: string[];
	try {
		files = readdirSync(places.readings).sort();
	} catch {
		// No folder yet: nothing was recorded.
		return [];
	}
	return files.flatMap((file) =>
		readFileSync(join(places.readings, file), "utf8")
			.split("\n")
			.filter((line) => line !== "")
			.map((line) => JSON.parse(line) as ReadingLine),
	);
}

/** A session with the extension loaded, on a branch of `start`'s entries. */
function loaded(start: unknown[] = []) {
	const handlers = new Map<string, Handler>();
	const entries: { customType: string; data: unknown }[] = [];
	const sent: unknown[] = [];
	let tool:
		| {
				execute: (
					...args: unknown[]
				) => Promise<{ content: { text: string }[] }>;
		  }
		| undefined;
	const pi = {
		events: { emit: answered, on: () => () => {} },
		on: (event: string, handler: Handler) => handlers.set(event, handler),
		registerTool: (registered: typeof tool & { name?: string }) => {
			if (registered.name === "standing") tool = registered;
		},
		appendEntry: (customType: string, data: unknown) =>
			entries.push({ customType, data }),
		sendMessage: (message: unknown) => sent.push(message),
	};
	standingWidget(pi as unknown as ExtensionAPI, {}, undefined, places);
	const ctx = {
		hasUI: false,
		mode: "rpc",
		sessionManager: {
			getBranch: () => [
				...start,
				...entries.map((entry) => ({ type: "custom", ...entry })),
			],
			getSessionId: () => SESSION,
		},
		ui: {
			theme: plainTheme(),
			setWidget() {},
			onTerminalInput: () => () => {},
		},
	};
	return {
		/** The readings the session's log was given, oldest first. */
		kept: () =>
			entries
				.filter((entry) => entry.customType === OWN_READING_ENTRY)
				.map((entry) => entry.data),
		/** What the extension handed pi to send as a message. */
		sent,
		start: () => handlers.get("session_start")?.({ reason: "startup" }, ctx),
		/** The reading a call's answer holds: the header and all after it. */
		call: async (params: object) => {
			const text =
				(await tool?.execute("call-1", params, undefined, undefined, ctx))
					?.content[0]?.text ?? "";
			const at = text.indexOf(HEADER);
			return {
				answer: at < 0 ? text : text.slice(0, at),
				reading: at < 0 ? undefined : text.slice(at),
			};
		},
	};
}

describe("a session's own reading, at a landing", () => {
	it("is said after the answer to the call that says a landing, under the harness's header", async () => {
		const session = loaded();
		waitsOnPerson("a");

		const { answer, reading } = await session.call({
			landed: "The fix merged",
		});

		expect(answer).toBe(
			"The standing is kept, but this session has no terminal to show a strip on. It reads:\nLanded: The fix merged\n",
		);
		expect(reading?.split("\n")).toEqual([
			HEADER,
			"This hypha's record names the person as its asker. This hypha's unchecked plan items, live hyphae under it, open changes, changes merged and not on the person's machines, and what it has waiting on the person: 1.",
			"Landings this hypha's record holds: 0.",
			"Mission: not stated.",
			"Questions put here in two hours and unanswered: 0.",
			"Waits it names: 0.",
		]);
	});

	it("is kept as one line of the machine's record and as an entry of the session's log, the same line", async () => {
		const session = loaded();
		mesh = { cell: "HRDLLP", unanswered: ["XL4N3E"], waits: 1 };

		await session.call({ landed: "The fix merged" });

		const line: ReadingLine = {
			kind: "reading",
			session: SESSION,
			cell: "HRDLLP",
			at: "2026-12-15T12:00:00.000Z",
			when: "landing",
			undelivered: 1,
			open: 0,
			landings: 0,
			reached: 0,
			merged_only: 0,
			mission: "unstated",
			unanswered: 1,
			spent_7d: null,
			not_known: 0,
			mission_at: null,
		};
		expect(recorded()).toEqual([line]);
		expect(session.kept()).toEqual([line]);
	});

	it("keeps in its line when the hypha's mission was stated, as its record holds that time", async () => {
		seedQuest(questState(), "Calm Water", {
			id: QUEST,
			_extra: {
				asker: "person",
				purpose: "Keep the osprey's ledger within a day",
				"done-when": "the ledger closes daily for a week",
				"mission-by": "cell",
				"mission-at": "2026-12-15T09:39:29.371Z",
				"mission-changes": 1,
			},
		});

		const { reading } = await loaded().call({ landed: "The fix merged" });

		expect(reading?.split("\n")[3]).toBe(
			"Mission: stated 15 Dec by its cell; what ends it is a condition.",
		);
		expect(recorded().map((line) => [line.mission, line.mission_at])).toEqual([
			["stated", "2026-12-15T09:39:29.371Z"],
		]);
	});

	it("says under its landings what the hypha spent in the seven days before, and keeps it in its line", async () => {
		const asked: unknown[] = [];
		ledger = async (quest, since) => {
			asked.push([quest, since]);
			return { here: 10.34, said: 2 };
		};
		const session = loaded();

		const { reading } = await session.call({ landed: "The fix merged" });

		expect(reading?.split("\n").slice(2, 4)).toEqual([
			"Landings this hypha's record holds: 0.",
			"Spent on this hypha in seven days: $12.34 (of it $2.00 said from other machines).",
		]);
		expect(asked).toEqual([[QUEST, NOON - 7 * DAY]]);
		expect(recorded().map((line) => line.spent_7d)).toEqual([12.34]);
	});

	it("asks nothing of the ledger where no count moved, and never for a session on no hypha", async () => {
		let asks = 0;
		ledger = async () => {
			asks += 1;
			return { here: 1, said: 0 };
		};
		const session = loaded();
		await session.call({ landed: "The fix merged" });
		await session.call({ landed: "The fix merged, and its test" });
		places = { ...places, questOf: async () => undefined };
		const { reading } = await loaded().call({ landed: "The fix merged" });

		expect(asks).toBe(1);
		expect(reading).not.toContain("Spent");
	});

	it("is not said again for what the hypha spent alone, which moves with every turn", async () => {
		let dollars = 1;
		ledger = async () => ({ here: dollars, said: 0 });
		const session = loaded();
		await session.call({ landed: "The fix merged" });
		dollars = 9;

		const { reading } = await session.call({ landed: "The fix merged again" });

		expect([reading, recorded().length]).toEqual([undefined, 1]);
	});

	it.each([
		["a Now line", { now: "Reading the gate's log" }],
		["a wait", { waitingOn: "The gate" }],
		["a landing cleared", { landed: "" }],
	])("is not said at a call that says %s", async (_what, params) => {
		const session = loaded();

		const { reading } = await session.call(params);

		expect([reading, recorded(), session.kept()]).toEqual([undefined, [], []]);
	});

	it("is said again only where a count moved since the one before", async () => {
		const session = loaded();
		const first = await session.call({ landed: "The fix merged" });
		vi.setSystemTime(NOON + 60_000);
		const same = await session.call({ landed: "The fix merged, and its test" });
		waitsOnPerson("a");
		vi.setSystemTime(NOON + 120_000);
		const moved = await session.call({ landed: "The second fix merged" });

		expect([
			first.reading !== undefined,
			same.reading,
			moved.reading !== undefined,
		]).toEqual([true, undefined, true]);
		expect(recorded().map((line) => [line.at, line.open])).toEqual([
			["2026-12-15T12:00:00.000Z", 0],
			["2026-12-15T12:02:00.000Z", 1],
		]);
	});

	it("does not count a wait the session names as a count that moved", async () => {
		const session = loaded();
		await session.call({ landed: "The fix merged" });
		mesh = { cell: "HRDLLP", unanswered: [], waits: 3 };

		const { reading } = await session.call({ landed: "The fix merged again" });

		expect([reading, recorded().length]).toEqual([undefined, 1]);
	});

	it("reads the one before from the session's own log, as a session started again does", async () => {
		const before = loaded();
		await before.call({ landed: "The fix merged" });
		const [line] = before.kept();
		const again = loaded([
			{ type: "custom", customType: OWN_READING_ENTRY, data: line },
		]);
		vi.setSystemTime(NOON + 60_000);

		const { reading } = await again.call({ landed: "The fix merged" });

		expect([reading, recorded().length]).toEqual([undefined, 1]);
	});

	it("takes no reading of another session's, which a forked log holds, for its own", async () => {
		const other = loaded();
		await other.call({ landed: "The fix merged" });
		const [line] = other.kept();
		const fork = loaded([
			{
				type: "custom",
				customType: OWN_READING_ENTRY,
				data: { ...(line as ReadingLine), session: "another-session" },
			},
		]);
		vi.setSystemTime(NOON + 60_000);

		const { reading } = await fork.call({ landed: "The fix merged" });

		expect(reading !== undefined, "the fork's first reading is said").toBe(
			true,
		);
	});

	it("is not said where no mesh names the address the session signs with", async () => {
		const session = loaded();
		mesh = undefined;

		const { answer, reading } = await session.call({
			landed: "The fix merged",
		});

		expect([reading, recorded(), session.kept()]).toEqual([undefined, [], []]);
		expect(answer).toContain("Landed: The fix merged");
	});

	it("is not said where the machine's record can't keep its line, and the log is given none", async () => {
		// A file where the folder of readings should be.
		places = {
			...places,
			readings: join(questState().questsRoot, QUEST, "README.md"),
		};
		const session = loaded();

		const { answer, reading } = await session.call({
			landed: "The fix merged",
		});

		expect([reading, session.kept()]).toEqual([undefined, []]);
		expect(answer).toContain("Landed: The fix merged");
	});

	it("leaves the call's answer as it was where the record can't be counted", async () => {
		places = {
			...places,
			questsOf: () => Promise.reject(new Error("no config")),
		};
		const session = loaded();

		const { answer, reading } = await session.call({
			landed: "The fix merged",
		});

		expect([reading, recorded(), session.kept()]).toEqual([undefined, [], []]);
		expect(answer).toBe(
			"The standing is kept, but this session has no terminal to show a strip on. It reads:\nLanded: The fix merged",
		);
	});

	it("starts no turn and sends no message: it only rides the tool's answer", async () => {
		const session = loaded();
		await session.start();

		await session.call({ landed: "The fix merged" });

		expect(session.sent).toEqual([]);
	});

	it("counts a session on no hypha, claiming no plan and no record for it", async () => {
		places = { ...places, questOf: async () => undefined };
		const session = loaded();

		const { reading } = await session.call({ landed: "The fix merged" });

		expect(reading?.split("\n").slice(1, 3)).toEqual([
			"This session is on no hypha, so no record names an asker. Open things counted with no hypha: 0.",
			"Landings counted with no hypha: 0.",
		]);
	});
});

describe("how far a landing came, in a session's own reading", () => {
	const WIDGETS = "github.com/acme/widgets";
	const KESTREL = "1".repeat(40);
	const HOUR = 60 * 60_000;

	/** The quest's one change, merged onto trunk an hour before noon. */
	function landed(): void {
		const url = "https://github.com/acme/widgets/pull/1";
		keepProposed(places.ownChanges, QUEST, [url]);
		const [change] = ownChanges(places.ownChanges, QUEST);
		if (change === undefined) throw new Error(`${url} is not kept`);
		keepStands(change, {
			state: "merged",
			onTrunk: true,
			base: "main",
			mergedAt: NOON - HOUR,
			readAt: NOON,
		});
	}

	/** The node says one machine is built from a commit. */
	const kestrelBuilt = () =>
		Promise.resolve([{ machine: "kestrel", commit: KESTREL, since: NOON }]);

	/** Every step waiting its turn has had it. */
	const settled = () => new Promise((resolve) => setImmediate(resolve));

	it.each([
		["reached", NOON, "reached: 1", [0, 0, 1, 0]],
		[
			"merged and not reached, and so open",
			NOON - 2 * HOUR,
			"merged and not reached: 1",
			[1, 1, 0, 1],
		],
	] as const)(
		"is said as %s by the point of trunk the build of the person's machine is kept as holding, and names the machine",
		async (_what, made, said, counts) => {
			landed();
			built = kestrelBuilt();
			keepOfCommit(places.trunkHeld, KESTREL, WIDGETS, made, NOON);

			const { reading } = await loaded().call({ landed: "The fix merged" });

			expect(reading?.split("\n")[2]).toBe(
				`Landings this hypha's record holds: 1; ${said}. Reach is read on kestrel.`,
			);
			expect(
				recorded().map((line) => [
					line.undelivered,
					line.open,
					line.reached,
					line.merged_only,
				]),
			).toEqual([counts]);
			expect(ghAsked).toEqual([]);
		},
	);

	it("is said as not known where no node says a build, and no host is asked", async () => {
		landed();
		keepOfCommit(places.trunkHeld, KESTREL, WIDGETS, NOON, NOON);

		const { reading } = await loaded().call({ landed: "The fix merged" });
		await settled();

		expect(reading?.split("\n")[2]).toBe(
			"Landings this hypha's record holds: 1; not known as reached: 1.",
		);
		expect(ghAsked).toEqual([]);
	});

	it("is said as not known while the host has not said what the build holds, which is asked without the call waiting, and said again as reached once it is kept", async () => {
		landed();
		built = kestrelBuilt();
		let answer: (said: string) => void = () => {};
		gh = () =>
			new Promise((resolve) => {
				answer = resolve;
			});
		const session = loaded();

		const first = await session.call({ landed: "The fix merged" });
		answer(JSON.stringify({ status: "ahead", made: "2026-12-15T12:00:00Z" }));
		await settled();
		vi.setSystemTime(NOON + 60_000);
		const second = await session.call({ landed: "The fix merged" });

		expect([
			first.reading?.split("\n")[2],
			second.reading?.split("\n")[2],
		]).toEqual([
			"Landings this hypha's record holds: 1; not known as reached: 1. Reach is not known on kestrel.",
			"Landings this hypha's record holds: 1; reached: 1. Reach is read on kestrel.",
		]);
		expect(ghAsked.map((args) => args[3])).toEqual([
			`repos/acme/widgets/compare/main...${KESTREL}`,
		]);
	});

	it("is said again once a landing not known is known as not reached, though no other count moved, and not a third time", async () => {
		const OSPREY = "2".repeat(40);
		landed();
		built = Promise.resolve([
			{ machine: "kestrel", commit: KESTREL, since: NOON },
			{ machine: "osprey", commit: OSPREY, since: NOON },
		]);
		keepOfCommit(places.trunkHeld, KESTREL, WIDGETS, NOON - 2 * HOUR, NOON);
		let answer: (said: string) => void = () => {};
		gh = () =>
			new Promise((resolve) => {
				answer = resolve;
			});
		const session = loaded();

		const first = await session.call({ landed: "The fix merged" });
		answer(JSON.stringify({ status: "behind", made: "2026-12-15T10:00:00Z" }));
		await settled();
		vi.setSystemTime(NOON + 60_000);
		const second = await session.call({ landed: "The fix merged" });
		vi.setSystemTime(NOON + 120_000);
		const third = await session.call({ landed: "The fix merged" });

		expect(
			[first, second, third].map((call) => call.reading?.split("\n")[2]),
		).toEqual([
			// A machine the host has not answered for holds the whole trunk back.
			"Landings this hypha's record holds: 1; not known as reached: 1. Reach is not known on kestrel and osprey.",
			"Landings this hypha's record holds: 1; merged and not reached: 1. Reach is read on kestrel and osprey.",
			undefined,
		]);
		expect(
			recorded().map((line) => [
				line.open,
				line.reached,
				line.merged_only,
				line.not_known,
			]),
		).toEqual([
			[1, 0, 1, 1],
			[1, 0, 1, 0],
		]);
	});

	it("asks no host where the hypha has landed nothing, and is said all the same where the host can't be asked", async () => {
		built = kestrelBuilt();
		const none = await loaded().call({ landed: "The fix merged" });
		await settled();
		const asksWithNone = ghAsked.length;
		landed();
		gh = () => Promise.reject(new Error("no gh on this machine"));
		vi.setSystemTime(NOON + 60_000);

		const { reading } = await loaded().call({ landed: "The fix merged" });
		await settled();

		expect([none.reading !== undefined, asksWithNone]).toEqual([true, 0]);
		expect(reading?.split("\n")[2]).toBe(
			"Landings this hypha's record holds: 1; not known as reached: 1. Reach is not known on kestrel.",
		);
	});

	it("is said as not known where the node is slow to say a build, within the reading's own time", async () => {
		landed();
		keepOfCommit(places.trunkHeld, KESTREL, WIDGETS, NOON, NOON);
		places = {
			...places,
			built: (patience) =>
				new Promise((resolve) =>
					setTimeout(() => resolve(undefined), patience),
				),
		};

		const read = await readingAtLanding(
			places,
			{ emit: answered },
			SESSION,
			undefined,
			NOON,
			200,
		);

		expect(read?.said.split("\n")[2]).toBe(
			"Landings this hypha's record holds: 1; not known as reached: 1.",
		);
	});
});

describe("a reading that is slow to count", () => {
	/** A bus on which the mesh answers what it holds of the session. */
	const answering = { emit: answered };

	/** Every step waiting its turn has had it. */
	const settled = () => new Promise((resolve) => setImmediate(resolve));

	it("is said in time where nothing holds it", async () => {
		const read = await readingAtLanding(
			places,
			answering,
			SESSION,
			undefined,
			NOON,
			5,
		);

		expect([read?.said.startsWith(HEADER), recorded()]).toEqual([
			true,
			[read?.line],
		]);
	});

	it("is said without what the hypha spent where the ledger is slow to answer, and its line keeps none", async () => {
		ledger = () => new Promise(() => {});

		const read = await readingAtLanding(
			places,
			answering,
			SESSION,
			undefined,
			NOON,
			200,
		);

		expect(read?.said.startsWith(HEADER), "it is said").toBe(true);
		expect(read?.said).not.toContain("Spent");
		expect(recorded().map((line) => line.spent_7d)).toEqual([null]);
	});

	it("is not waited on past its time, and is neither said nor kept once it is counted after", async () => {
		let say: (quest: string) => void = () => {};
		places = {
			...places,
			questOf: () =>
				new Promise((resolve) => {
					say = resolve;
				}),
		};

		const read = await readingAtLanding(
			places,
			answering,
			SESSION,
			undefined,
			NOON,
			5,
		);
		say(QUEST);
		await settled();

		expect([read, recorded()]).toEqual([undefined, []]);
	});

	it("throws nothing where its count fails after the call went on", async () => {
		let fail: (why: Error) => void = () => {};
		places = {
			...places,
			questOf: () =>
				new Promise((_, reject) => {
					fail = reject;
				}),
		};

		const read = await readingAtLanding(
			places,
			answering,
			SESSION,
			undefined,
			NOON,
			5,
		);
		fail(new Error("the session's record can't be read"));
		await settled();

		expect([read, recorded()]).toEqual([undefined, []]);
	});
});

describe("a session's last reading, on a machine it was carried to", () => {
	/** A log that holds the reading a session was said on another machine. */
	async function carried(
		at = NOON,
	): Promise<{ line: unknown; log: unknown[] }> {
		vi.setSystemTime(at);
		const elsewhere = loaded();
		await elsewhere.call({ landed: "The fix merged" });
		const [line] = elsewhere.kept();
		// The machine it left keeps its record; this one holds none of it.
		rmSync(places.readings, { recursive: true, force: true });
		return {
			line,
			log: [{ type: "custom", customType: OWN_READING_ENTRY, data: line }],
		};
	}

	it("is written to the machine's record as the session starts, unchanged, under its own time", async () => {
		const { line, log } = await carried();
		vi.setSystemTime(NOON + 2 * DAY);

		await loaded(log).start();

		expect(recorded()).toEqual([line]);
		expect(readdirSync(places.readings)).toEqual(["2026-12-15.jsonl"]);
	});

	it("is written once, however often the session starts there", async () => {
		const { line, log } = await carried();

		await loaded(log).start();
		await loaded(log).start();

		expect(recorded()).toEqual([line]);
	});

	it("is left unwritten once it is older than a reader looks back", async () => {
		const { log } = await carried();
		vi.setSystemTime(NOON + 7 * DAY + 1);

		await loaded(log).start();

		expect(recorded()).toEqual([]);
	});

	it("is found beside other sessions' lines and torn ones, and not taken for theirs", async () => {
		const { line, log } = await carried();
		keepReading(places.readings, {
			...(line as ReadingLine),
			session: "another",
		});
		appendFileSync(join(places.readings, "2026-12-15.jsonl"), '{"kind":"rea\n');

		await loaded(log).start();

		expect(
			readFileSync(join(places.readings, "2026-12-15.jsonl"), "utf8")
				.split("\n")
				.at(-2),
		).toBe(JSON.stringify(line));
	});

	it("writes nothing for a session that was never said one", async () => {
		await loaded().start();

		expect(recorded()).toEqual([]);
	});
});
