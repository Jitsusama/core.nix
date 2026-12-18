/**
 * A session's own record, counted for its reading: who its quest's
 * record names as asker, what the quest named and left open, the
 * changes of its own that record says are on trunk since its mission,
 * the mission, and what of the mesh is put to the session itself;
 * and how far each landing came, by what the machines the person
 * works at hold of its trunk.
 */

import { chmodSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Lease } from "../../../lib/mesh/lease.ts";
import {
	keepProposed,
	ownerFolder,
} from "../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
	type Stands,
} from "../../../lib/mesh/looks/own-landed.ts";
import { keepOfCommit } from "../../../lib/mesh/looks/trunk-held.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	type OwnRecordPlaces,
	ownLeft,
	ownMission,
	ownRecordCounted,
	putHereUnanswered,
	trunksLanded,
	waitsNamed,
} from "../../../lib/mesh/own-record.ts";
import {
	addWaiting,
	type WaitingItem,
	waitingFile,
} from "../../../lib/mesh/waiting.ts";
import type { QuestStatus } from "../../../lib/quest/index.ts";
import {
	seedDocument,
	seedQuest,
	useQuestsRoot,
} from "../../core/quest/support/quests.ts";

const NOON = Date.parse("2026-12-15T12:00:00Z");
const HOUR = 60 * 60_000;
const QUIET = { unanswered: [], waits: 0 } as const;

const questState = useQuestsRoot();
let folder: string;
beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "own-record-"));
});
afterEach(() => rmSync(folder, { recursive: true, force: true }));

const places = (): OwnRecordPlaces => ({
	quests: questState().questsRoot,
	ownChanges: join(folder, "own-changes"),
	waiting: join(folder, "waiting"),
});

/** A mission stated at `at`, as a README's front matter keeps one. */
const mission = (at: number, end: Record<string, string>) => ({
	purpose: "Keep the osprey's ledger within a day",
	...end,
	"mission-by": "cell",
	"mission-at": new Date(at).toISOString(),
	"mission-changes": 0,
});

/** A quest on disk whose front matter also says `extra`; its id. */
function quest(
	id: string,
	extra: Record<string, unknown> = {},
	over: {
		parent?: string;
		primaryPlanId?: string;
		status?: QuestStatus;
	} = {},
): string {
	seedQuest(questState(), "Calm Water", {
		id,
		parent: over.parent ?? null,
		...(over.status ? { status: over.status } : {}),
		...(over.primaryPlanId ? { primaryPlanId: over.primaryPlanId } : {}),
		...(Object.keys(extra).length > 0 ? { _extra: extra } : {}),
	});
	return id;
}

/** A pull request's page in a made-up repository. */
const pull = (number: number) =>
	`https://github.com/acme/widgets/pull/${number}`;

/** Keep the change at `url` as the quest's, standing as `stands` where given. */
function proposed(id: string, url: string, stands?: Omit<Stands, "readAt">) {
	const dir = places().ownChanges;
	keepProposed(dir, id, [url]);
	if (stands === undefined) return;
	const change = ownChanges(dir, id).find((one) => one.url === url);
	if (change === undefined) throw new Error(`${url} is not kept`);
	keepStands(change, { ...stands, readAt: NOON });
}

const waits = (id: string, item: string): WaitingItem => ({
	id: item,
	title: "Press the button",
	why: "only a hand can",
	minutes: 1,
	window: null,
	quest: id,
	ready: true,
	doneWhen: { by: "person" },
});

describe("a session's own record, counted", () => {
	it("counts nothing for a session on no quest, and says so of its asker", () => {
		expect(ownRecordCounted(places(), undefined, QUIET)).toEqual({
			asker: { by: "no-quest" },
			open: 0,
			landed: { reached: 0, mergedOnly: 0, unknown: 0 },
			unanswered: [],
			waits: 0,
		});
	});

	it("hands on what the mesh holds of the session as it was given", () => {
		const read = ownRecordCounted(places(), undefined, {
			unanswered: ["XL4N3E", "XL4N3E"],
			waits: 2,
		});

		expect([read.unanswered, read.waits]).toEqual([["XL4N3E", "XL4N3E"], 2]);
	});

	it.each([
		["the person", { asker: "person" }, { by: "person" }],
		["nobody", {}, { by: "nobody" }],
		["nobody, in an empty line", { asker: "" }, { by: "nobody" }],
		["a cell", { asker: "FZ9MFJ" }, { by: "cell", address: "FZ9MFJ" }],
		[
			"the cell its work split from, where it names no asker",
			{ "split-from": "tern02" },
			{ by: "cell", address: "TERN02" },
		],
	])(
		"reads who the quest's record names as its asker: %s",
		(_who, extra, asker) => {
			const id = quest("QEST-20261215-ABC123", extra);

			expect(ownRecordCounted(places(), id, QUIET).asker).toEqual(asker);
		},
	);

	it("reads the quest that leads one that names none as its asker, and never the person by the quest above", () => {
		const top = quest("QEST-20261201-TOP111", { asker: "person" });
		const mid = quest(
			"QEST-20261202-MID222",
			{ asker: "TOP111" },
			{ parent: top },
		);
		const low = quest("QEST-20261203-LOW333", {}, { parent: mid });
		const side = quest("QEST-20261204-SIDE44", {}, { parent: top });

		expect(
			[low, side].map((id) => ownRecordCounted(places(), id, QUIET).asker),
		).toEqual([
			{ by: "cell", address: "MID222" },
			{ by: "cell", address: "TOP111" },
		]);
	});

	it("reads a quest this machine holds no record of as one that names nobody", () => {
		const read = ownRecordCounted(places(), "QEST-20261215-GONE00", QUIET);

		expect([read.asker, read.open, read.mission]).toEqual([
			{ by: "nobody" },
			0,
			undefined,
		]);
	});

	it("counts as open the plan's unchecked items, the quests under it still live, the changes that may be open and what waits on the person, each once", () => {
		const id = quest(
			"QEST-20261215-ABC123",
			{ asker: "person" },
			{ primaryPlanId: "PLAN-20261215-PLAN01" },
		);
		seedDocument(
			join(questState().questsRoot, id),
			{ id: "PLAN-20261215-PLAN01" },
			"\n# The plan\n\n## Work\n- [x] one\n- [ ] two\n- [ ] three\n",
		);
		proposed(id, pull(1), { state: "open" });
		proposed(id, pull(2));
		proposed(id, pull(3), { state: "merged", onTrunk: true, mergedAt: NOON });
		proposed(id, pull(4), { state: "closed" });
		addWaiting(places().waiting, waits(id, "a"));
		addWaiting(places().waiting, waits(id, "b"));
		addWaiting(places().waiting, waits("QEST-20261215-OTHER1", "c"));
		quest("QEST-20261215-LIVE01", {}, { parent: id });
		quest("QEST-20261215-LIVE02", {}, { parent: id, status: "paused" });
		quest("QEST-20261215-DONE03", {}, { parent: id, status: "concluded" });
		quest("QEST-20261215-GONE04", {}, { parent: id, status: "retired" });
		quest("QEST-20261215-DEEP05", {}, { parent: "QEST-20261215-LIVE01" });

		expect(ownRecordCounted(places(), id, QUIET).open).toBe(2 + 2 + 2 + 2);
	});

	it("counts no plan item where the quest names no primary plan, and one thing open where the plan it names is gone", () => {
		const bare = quest("QEST-20261215-ABC123");
		const lost = quest(
			"QEST-20261215-DEF456",
			{},
			{ primaryPlanId: "PLAN-20261215-PLAN02" },
		);

		expect(
			[bare, lost].map((id) => ownRecordCounted(places(), id, QUIET).open),
		).toEqual([0, 1]);
	});

	// One who may read anything reads it all the same.
	it.skipIf(process.getuid?.() === 0)(
		"counts one thing open where the folder of quests is there and can't be read, since the quests under it are not known",
		() => {
			const id = quest("QEST-20261215-ABC123", { asker: "ZZZ999" });
			const root = questState().questsRoot;
			chmodSync(root, 0o000);
			try {
				const read = ownRecordCounted(places(), id, QUIET);

				expect([read.asker, read.open]).toEqual([{ by: "nobody" }, 1]);
			} finally {
				chmodSync(root, 0o700);
			}
		},
	);

	it("counts nothing open where there is no folder of quests at all", () => {
		const nowhere = { ...places(), quests: join(folder, "no-quests") };

		const read = ownRecordCounted(nowhere, "QEST-20261215-ABC123", QUIET);

		expect([read.asker, read.open]).toEqual([{ by: "nobody" }, 0]);
	});

	it("counts one thing open where what the quest has waiting on the person can't be read", () => {
		const id = quest("QEST-20261215-ABC123");
		addWaiting(places().waiting, waits(id, "a"));
		writeFileSync(waitingFile(places().waiting, id), "{ torn");

		expect(ownRecordCounted(places(), id, QUIET).open).toBe(1);
	});

	it("counts as landed the quest's own changes its record says are on trunk since the mission was stated, none of them as reached or not", () => {
		const stated = NOON - 4 * HOUR;
		const id = quest(
			"QEST-20261215-ABC123",
			mission(stated, { "done-when": "the ledger closes daily for a week" }),
		);
		proposed(id, pull(1), {
			state: "merged",
			onTrunk: true,
			mergedAt: stated - 1,
		});
		proposed(id, pull(2), { state: "merged", onTrunk: true, mergedAt: stated });
		proposed(id, pull(3), {
			state: "merged",
			onTrunk: true,
			mergedAt: NOON - HOUR,
		});
		proposed(id, pull(4), {
			state: "merged",
			onTrunk: false,
			base: "a-branch-nothing-here-holds",
			mergedAt: NOON - HOUR,
		});
		proposed(id, pull(5), { state: "open" });
		proposed(id, pull(6), { state: "closed" });

		const read = ownRecordCounted(places(), id, QUIET);

		expect(read.landed).toEqual({ reached: 0, mergedOnly: 0, unknown: 2 });
		expect(read.mission).toEqual({ at: stated, by: "cell", end: "condition" });
	});

	it("counts every change the record says is on trunk where no mission is stated", () => {
		const id = quest("QEST-20261215-ABC123");
		proposed(id, pull(1), { state: "merged", onTrunk: true, mergedAt: 1 });
		proposed(id, pull(2), { state: "merged", onTrunk: true });

		const read = ownRecordCounted(places(), id, QUIET);

		expect([read.landed.unknown, read.mission]).toEqual([2, undefined]);
	});

	it("counts every change on trunk, and no mission, where the mission's time can't be read", () => {
		const id = quest("QEST-20261215-ABC123", {
			...mission(NOON, { "done-when": "the ledger closes daily for a week" }),
			"mission-at": "some time in the winter",
		});
		proposed(id, pull(1), { state: "merged", onTrunk: true, mergedAt: 1 });
		proposed(id, pull(2), { state: "merged", onTrunk: true });

		const read = ownRecordCounted(places(), id, QUIET);

		expect([read.landed.unknown, read.mission]).toEqual([2, undefined]);
	});

	it("says a mission with no bound by design as what it stands as", () => {
		const id = quest("QEST-20261215-ABC123", {
			...mission(NOON, { standing: "keeper" }),
			"mission-by": "starter",
		});

		expect(ownRecordCounted(places(), id, QUIET).mission).toEqual({
			at: NOON,
			by: "starter",
			end: "keeper",
		});
	});

	// One who may read anything reads it all the same.
	it.skipIf(process.getuid?.() === 0)(
		"counts one thing open, and no landing, where the record of what the quest proposed can't be read",
		() => {
			const id = quest("QEST-20261215-ABC123", { asker: "person" });
			proposed(id, pull(1), { state: "merged", onTrunk: true, mergedAt: NOON });
			proposed(id, pull(2), { state: "open" });
			proposed(id, pull(3), { state: "open" });
			const kept = ownerFolder(places().ownChanges, id);
			chmodSync(kept, 0o000);
			try {
				const read = ownRecordCounted(places(), id, QUIET);

				expect([read.open, read.landed.unknown, read.asker]).toEqual([
					1,
					0,
					{ by: "person" },
				]);
			} finally {
				chmodSync(kept, 0o700);
			}
		},
	);
});

describe("how far a quest's landings came", () => {
	const WIDGETS = "github.com/acme/widgets";
	const KESTREL = "1".repeat(40);
	const OSPREY = "2".repeat(40);
	const held = () => join(folder, "trunk-held");
	const machine = (name: string, commit: string) => ({
		machine: name,
		commit,
		since: NOON,
	});

	/** A quest with one landing four hours before noon and one an hour before. */
	function landedTwice(): string {
		const id = quest("QEST-20261215-ABC123", { asker: "person" });
		for (const [number, hours] of [
			[1, 4],
			[2, 1],
		] as const) {
			proposed(id, pull(number), {
				state: "merged",
				onTrunk: true,
				base: "main",
				mergedAt: NOON - hours * HOUR,
			});
		}
		return id;
	}

	/** The quest's reading against what is kept of `built`'s machines. */
	const against = (id: string, ...built: ReturnType<typeof machine>[]) => {
		const read = ownRecordCounted(places(), id, QUIET, {
			trunkHeld: held(),
			built,
		});
		return { landed: read.landed, machines: read.machines, open: read.open };
	};
	const BOTH = [machine("kestrel", KESTREL), machine("osprey", OSPREY)];

	it("counts a landing as reached where the build held against holds its merge, as merged and not reached where it doesn't yet, and that one as open", () => {
		const id = landedTwice();
		keepOfCommit(held(), KESTREL, WIDGETS, NOON - 2 * HOUR, NOON);

		expect(against(id, machine("kestrel", KESTREL))).toEqual({
			landed: { reached: 1, mergedOnly: 1, unknown: 0 },
			machines: { read: ["kestrel"], unknown: [] },
			open: 1,
		});
	});

	// The seal counts five kinds open, and what a session leaves as it
	// ends unfinished is said by the same count.
	it("says what a session ending unfinished leaves merged and on no machine held against, and nothing of it where none is held against", () => {
		const id = landedTwice();
		keepOfCommit(held(), KESTREL, WIDGETS, NOON - 2 * HOUR, NOON);
		const reach = { trunkHeld: held(), built: [machine("kestrel", KESTREL)] };

		expect(ownLeft(places(), id, reach).open.undelivered).toBe(1);
		expect(ownLeft(places(), id).open).not.toHaveProperty("undelivered");
	});

	it("counts every landing as not known, names no machine and counts none open, where nothing is held against or no machine says its build", () => {
		const id = landedTwice();
		keepOfCommit(held(), KESTREL, WIDGETS, NOON, NOON);
		const unknown = { reached: 0, mergedOnly: 0, unknown: 2 };

		expect(ownRecordCounted(places(), id, QUIET)).toMatchObject({
			landed: unknown,
			open: 0,
		});
		expect(against(id)).toEqual({
			landed: unknown,
			machines: undefined,
			open: 0,
		});
	});

	it("holds a trunk at the point of each machine that says its build, so the furthest behind decides", () => {
		const id = landedTwice();
		keepOfCommit(held(), KESTREL, WIDGETS, NOON - 2 * HOUR, NOON);
		keepOfCommit(held(), OSPREY, WIDGETS, NOON - 5 * HOUR, NOON);

		expect(against(id, ...BOTH)).toEqual({
			landed: { reached: 0, mergedOnly: 2, unknown: 0 },
			machines: { read: ["kestrel", "osprey"], unknown: [] },
			open: 2,
		});
	});

	it("leaves out of the deciding a machine built from a commit the repository doesn't hold, and names it as not known", () => {
		const id = landedTwice();
		keepOfCommit(held(), KESTREL, WIDGETS, NOON, NOON);
		keepOfCommit(held(), OSPREY, WIDGETS, "not-held", NOON);

		expect(against(id, ...BOTH)).toEqual({
			landed: { reached: 2, mergedOnly: 0, unknown: 0 },
			machines: { read: ["kestrel"], unknown: ["osprey"] },
			open: 0,
		});
	});

	it("holds a trunk against no machine while one that says its build gave no answer of it, and counts its landings open as the seal does", () => {
		const id = landedTwice();
		keepOfCommit(held(), KESTREL, WIDGETS, NOON, NOON);

		expect(against(id, ...BOTH)).toEqual({
			landed: { reached: 0, mergedOnly: 0, unknown: 2 },
			machines: { read: [], unknown: ["kestrel", "osprey"] },
			open: 2,
		});
	});

	// A session read its own change to the harness as «merged and not
	// reached» while it ran that very change.
	it("counts a change to the harness alone by the code a machine's living sessions run, and as not known where none says any", () => {
		const id = quest("QEST-20261215-ABC123", { asker: "person" });
		proposed(id, pull(1), {
			state: "merged",
			onTrunk: true,
			base: "main",
			mergedAt: NOON - HOUR,
			moves: "code",
		});
		const code = "3".repeat(40);
		keepOfCommit(held(), KESTREL, WIDGETS, NOON - 4 * HOUR, NOON);
		keepOfCommit(held(), code, WIDGETS, NOON, NOON);
		const running = {
			...machine("kestrel", KESTREL),
			code: [{ commit: code, loaded: NOON }],
		};

		expect(
			[against(id, running), against(id, machine("kestrel", KESTREL))],
			"with a living session running it, and with none saying its code, which is open as the seal holds on it",
		).toEqual([
			{
				landed: { reached: 1, mergedOnly: 0, unknown: 0 },
				machines: { read: ["kestrel"], unknown: [] },
				open: 0,
			},
			{
				landed: { reached: 0, mergedOnly: 0, unknown: 1 },
				machines: { read: [], unknown: ["kestrel"] },
				open: 1,
			},
		]);
	});

	it("names no machine for a quest that has landed nothing", () => {
		const id = quest("QEST-20261215-ABC123", { asker: "person" });
		keepOfCommit(held(), KESTREL, WIDGETS, NOON, NOON);

		expect(against(id, machine("kestrel", KESTREL)).machines).toBeUndefined();
	});

	it("names the trunk of each repository the quest landed on once, and none for a change not on trunk or a record that isn't there", () => {
		const id = landedTwice();
		proposed(id, "https://github.com/acme/gears/pull/7", {
			state: "merged",
			onTrunk: true,
			base: "trunk",
			mergedAt: NOON,
		});
		proposed(id, "https://github.com/acme/cogs/pull/8", {
			state: "open",
			base: "main",
		});

		expect(trunksLanded(places().ownChanges, id)).toEqual([
			{ repository: WIDGETS, trunk: "main" },
			{ repository: "github.com/acme/gears", trunk: "trunk" },
		]);
		expect(trunksLanded(places().ownChanges, "QEST-20261215-NONE00")).toEqual(
			[],
		);
	});
});

let made = 0;
/** A question put to HRDLLP by XL4N3E a minute before noon, but for `over`. */
function message(over: Partial<Message>): Message {
	made += 1;
	return {
		v: 1,
		id: `${made}-XL4N3E-1-${String(made).padStart(8, "0")}`,
		at: new Date(NOON - 60_000).toISOString(),
		from: "XL4N3E",
		to: ["@HRDLLP"],
		text: "which head is next?",
		intent: "question",
		pid: 1,
		...over,
	};
}

describe("the questions put to a session and unanswered", () => {
	const own = ["HRDLLP", "8AD2E66C"];
	const aliases = (address: string) =>
		own.includes(address) ? own : [address];
	const askers = (messages: Message[]) =>
		putHereUnanswered(messages, aliases, own, NOON);

	it("names who asked each, oldest first, by either address the session goes by", () => {
		const late = message({ from: "KP0L6A", to: ["@8AD2E66C"] });
		const early = message({ at: new Date(NOON - HOUR).toISOString() });

		expect(askers([late, early])).toEqual(["XL4N3E", "KP0L6A"]);
	});

	it("counts none the session answered, asked itself or was never put", () => {
		const answered = message({});
		const answer = message({
			from: "HRDLLP",
			to: ["@XL4N3E"],
			intent: "fyi",
			re: answered.id,
		});
		const asked = message({ from: "HRDLLP", to: ["@XL4N3E"] });
		const elsewhere = message({ to: ["@FZ9MFJ"] });
		const told = message({ intent: "fyi" });

		expect(askers([answered, answer, asked, elsewhere, told])).toEqual([]);
	});

	it("counts none older than two hours, vouched for by its node or from another realm", () => {
		const old = message({ at: new Date(NOON - 2 * HOUR - 1).toISOString() });
		const node = message({ from: "mycelium@kestrel", saidByNode: true });
		const far = message({ fromRealm: "work" });
		const kept = message({ at: new Date(NOON - 2 * HOUR).toISOString() });

		expect(askers([old, node, far, kept])).toEqual(["XL4N3E"]);
	});

	it("counts one merely signed with a node's name, as any peer's", () => {
		const shaped = message({ from: "mycelium@kestrel" });

		expect(askers([shaped])).toEqual(["mycelium@kestrel"]);
	});
});

describe("what a session's mission says of its end", () => {
	const OWN = "QEST-20261021-7M6JKG";
	const ABOVE = "QEST-20261021-5GV2AH";
	const ROOT = "QEST-20261001-HARBOR";
	const seeded = (status: Partial<Record<string, QuestStatus>> = {}) => {
		seedQuest(questState(), "Harbour", {
			id: ROOT,
			status: status[ROOT] ?? "active",
		});
		seedQuest(questState(), "Above", {
			id: ABOVE,
			parent: ROOT,
			status: status[ABOVE] ?? "active",
		});
		seedQuest(questState(), "Own", {
			id: OWN,
			parent: ABOVE,
			status: status[OWN] ?? "active",
			_extra: { asker: "KESTRL" },
		});
	};

	it("is its stretch and its asker, and no hypha sealed where each above it is live", () => {
		seeded();

		expect(ownMission(places(), OWN)).toEqual({
			stretchMs: 24 * HOUR,
			asker: { by: "cell", address: "KESTRL" },
		});
	});

	it.each<[string, Partial<Record<string, QuestStatus>>, object]>([
		[
			"its own, concluded",
			{ [OWN]: "concluded" },
			{ hypha: "7M6JKG", own: true },
		],
		[
			"the one above it, retired",
			{ [ABOVE]: "retired" },
			{ hypha: "5GV2AH", own: false },
		],
		[
			"the nearest sealed above it, past one that is live",
			{ [ROOT]: "concluded" },
			{ hypha: "HARBOR", own: false },
		],
		[
			"its own before any above it",
			{ [OWN]: "retired", [ROOT]: "concluded" },
			{ hypha: "7M6JKG", own: true },
		],
	])("names the hypha that is sealed: %s", (_what, status, movedOn) => {
		seeded(status);

		expect(ownMission(places(), OWN).movedOn).toEqual(movedOn);
	});

	it("names none sealed for a paused or blocked hypha, a session on none, or hyphae it can't read", () => {
		seeded({ [ABOVE]: "paused", [ROOT]: "blocked" });

		expect(ownMission(places(), OWN).movedOn).toBeUndefined();
		expect(ownMission(places(), undefined)).toEqual({
			stretchMs: undefined,
			asker: { by: "no-quest" },
		});
		expect(
			ownMission({ ...places(), quests: "/dev/null/nowhere" }, OWN),
		).toEqual({ stretchMs: undefined, asker: { by: "nobody" } });
	});
});

describe("the waits a session names", () => {
	const lease = (kind: Lease["kind"], until: number): Lease => ({
		kind,
		subject: "1-XL4N3E-1-00000001",
		since: new Date(NOON - HOUR).toISOString(),
		until: new Date(until).toISOString(),
	});

	it("are its wait leases that have not lapsed, counted", () => {
		const leases = [
			lease("wait", NOON + 1),
			lease("wait", NOON + HOUR),
			lease("wait", NOON),
			lease("change", NOON + HOUR),
			lease("hold", NOON + HOUR),
		];

		expect(waitsNamed(leases, NOON)).toBe(2);
	});
});
