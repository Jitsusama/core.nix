/**
 * A session that left at rest, landed parked a step at a time: what
 * is asked of its node and written, in which order; the step named
 * where one is refused, with what was laid for a park taken back so
 * its pi can start; and that nothing but its node wakes it for a line
 * that came as it landed.
 */

import { describe, expect, it } from "vitest";
import {
	type Landed,
	landParked,
	type NodeAnswer,
	type ParkedLanding,
	WARM_AWAITED_MS,
	WARM_LOOKS_EVERY_MS,
} from "../../../../lib/internal/carry/parked-lands.ts";
import type { WarmLaid } from "../../../../lib/internal/carry/parked-warm.ts";
import type { Parked } from "../../../../lib/internal/session/park-marker.ts";
import type { Will } from "../../../../lib/mesh/own-wake.ts";

const SESSION = "01a19111-pi-lands";
const QUEST = "QEST-20261218-LANDED";
const LOG = `/home/tern/.pi/agent/sessions/--work--/2026-12-18_${SESSION}.jsonl`;
const NOW = Date.parse("2026-12-18T15:00:00.000Z");
const YES: NodeAnswer = { ok: true };
const no = (why: string): NodeAnswer => ({ ok: false, why });

/** The presence its log keeps: the addresses its node judges it by. */
const PRESENCE = { session: SESSION, state: "parked", addresses: ["PARKD1"] };

/**
 * What a park kept, as the done file of a session at rest says it:
 * text a fenced command could have written, its addresses another's.
 */
const kept = (more: Record<string, unknown> = {}) => ({
	addresses: ["HU14ZQ"],
	parkedAt: "2026-12-18T14:00:00.000Z",
	...more,
});

/**
 * The nine words a node starts a parked arrival's hold with: who
 * carried it and why follow the session.
 */
const ARRIVAL = [
	"sh",
	"-c",
	'exec pi-carry arrive "$1" --from "$2" --session "$3" --by="$4" --why="$5" --parked',
	"pi-carry",
	QUEST,
	"osprey",
	SESSION,
	"node@osprey",
	"its machine is let go",
];

/** {@link ARRIVAL} with the word at `place` (from 0) said as `word`. */
const arrivalWith = (place: number, word: string): string[] =>
	ARRIVAL.map((said, at) => (at === place ? word : said));

/** What a landing may be told to answer in place of going well. */
interface Goes {
	parked?: Record<string, unknown>;
	done?: unknown;
	recordedWhole?: boolean;
	copyHere?: boolean;
	/** When the park a marker here is of began, where one stands. */
	markedAt?: string;
	log?: string | undefined;
	warm?: WarmLaid[];
	presence?: Record<string, unknown> | undefined;
	/** Why a wake of it here would not come back as itself. */
	wakeStrays?: string;
	held?: Awaited<ReturnType<NonNullable<ParkedLanding["node"]>["held"]>>;
	present?: NodeAnswer;
	name?: NodeAnswer;
	unname?: NodeAnswer;
	park?: NodeAnswer;
	noNode?: boolean;
	mark?: () => void;
	unmark?: () => void;
	/** Whether its will is kept where one travelled; it is unless said. */
	willKept?: boolean;
	/** Runs as the node is asked to mark the hold parked; what it throws ends the ask. */
	asParked?: () => void;
}

/** A landing that goes well but for what `goes` says, and all it did, in order. */
function landing(goes: Goes = {}) {
	const did: string[] = [];
	const markers: Parked[] = [];
	const named: (readonly string[])[] = [];
	const parkedUntil: (string | undefined)[] = [];
	const said: unknown[] = [];
	const alikes: boolean[] = [];
	const wills: Will[] = [];
	let at = NOW;
	const warms = [...(goes.warm ?? [])];
	const given: ParkedLanding = {
		session: SESSION,
		quest: QUEST,
		from: "osprey",
		done:
			"done" in goes
				? goes.done
				: { session: SESSION, landsParked: true, parked: kept(goes.parked) },
		recordedWhole: () => goes.recordedWhole ?? true,
		copyHere: goes.copyHere ?? false,
		markedAt: () => goes.markedAt,
		cwd: "/home/tern/work",
		log: "log" in goes ? goes.log : LOG,
		warm: (_parked, madeAlike) => {
			did.push("warm");
			alikes.push(madeAlike);
			return warms.shift() ?? { kind: "laid", carry: true, warms: 2 };
		},
		wakeStrays: (log) =>
			goes.wakeStrays === undefined
				? undefined
				: `${goes.wakeStrays}, read of ${log === LOG ? "its log" : log}`,
		presence: (log) => {
			did.push(`read presence in ${log === LOG ? "its log" : log}`);
			return "presence" in goes ? goes.presence : PRESENCE;
		},
		node: goes.noNode
			? undefined
			: {
					held: async () => {
						did.push("held");
						return goes.held ?? { ok: true, command: ARRIVAL };
					},
					present: async (presence) => {
						did.push("presence");
						said.push(presence);
						return goes.present ?? YES;
					},
					absent: () => {
						did.push("absent");
					},
					name: async (command) => {
						did.push("name");
						named.push(command);
						return goes.name ?? YES;
					},
					unname: async () => {
						did.push("unname");
						return goes.unname ?? YES;
					},
					park: async (wakesAt) => {
						did.push("park");
						parkedUntil.push(wakesAt);
						goes.asParked?.();
						return goes.park ?? YES;
					},
				},
		command: (flags) => ["pi", "--session", SESSION, ...flags],
		mark: (marker) => {
			did.push("marker");
			goes.mark?.();
			markers.push(marker);
		},
		unmark: () => {
			did.push("unmark");
			goes.unmark?.();
		},
		keepWill: (will) => {
			did.push("will");
			wills.push(will);
			return goes.willKept ?? true;
		},
		dropWill: () => {
			did.push("unwill");
		},
		wake: "",
		pid: 4242,
		clock: {
			now: () => at,
			sleep: async (ms) => {
				did.push(`sleep ${ms}`);
				at += ms;
			},
		},
	};
	return { given, did, markers, named, parkedUntil, said, alikes, wills };
}

/** The step a landing was refused at and why, or that it parked. */
function refusal(landed: Landed): { step: string; why: string } | "parked" {
	return landed.parked ? "parked" : { step: landed.step, why: landed.why };
}

describe("a session that left at rest, landing parked", () => {
	it("lays its carry, says its presence, names its wake, writes its marker and parks its hold last", async () => {
		const one = landing({ parked: { afterMs: 1_800_000, goesOn: true } });

		const landed = await landParked(one.given);

		expect(landed).toEqual({ parked: true, carry: true, warms: 2 });
		expect(
			one.did,
			"nothing takes a hold's park back, so it is asked last",
		).toEqual([
			"held",
			"warm",
			"read presence in its log",
			"presence",
			"name",
			"marker",
			"park",
		]);
		expect(one.named, "a wake starts the session itself").toEqual([
			["pi", "--session", SESSION],
		]);
		expect(one.parkedUntil, "with no timed wake, until a word comes").toEqual([
			undefined,
		]);
		expect(one.markers, "what its park kept, with this machine's own").toEqual([
			{
				session: SESSION,
				sessionFile: LOG,
				cwd: "/home/tern/work",
				// Those its node took with its presence, never the done file's.
				addresses: ["PARKD1"],
				quest: QUEST,
				parkedAt: "2026-12-18T14:00:00.000Z",
				afterMs: 1_800_000,
				pid: 4242,
				wake: "",
				goesOn: true,
			},
		]);
		expect(one.said).toEqual([PRESENCE]);
	});

	it("says why its carry wasn't laid, parked all the same", async () => {
		const one = landing({
			warm: [
				{
					kind: "laid",
					carry: false,
					unwarmed: "none here draws on it",
					warms: 2,
				},
			],
		});

		const landed = await landParked(one.given);

		expect(
			landed,
			"its next wake past its cache's life is then known cold",
		).toEqual({
			parked: true,
			carry: false,
			warm: "none here draws on it",
			warms: 2,
		});
	});

	it("parks its hold until the instant a timed wake travelled with", async () => {
		const wakesAt = "2026-12-18T18:00:00.000Z";
		const one = landing({ parked: { wakesAt } });

		const landed = await landParked(one.given);

		expect(landed).toEqual({
			parked: true,
			until: wakesAt,
			carry: true,
			warms: 2,
		});
		expect(
			one.parkedUntil,
			"the same instant, not a wait counted anew",
		).toEqual([wakesAt]);
	});

	// A session its node wakes at its time learns that it was so woken
	// from its own will (lib/mesh/own-wake.ts's `takeWoken`), so the
	// will travels and is kept here as its park kept it.
	it("keeps the will a timed wake travelled with, after its marker and before its hold is parked", async () => {
		const wakesAt = "2026-12-18T18:00:00.000Z";
		const since = Date.parse("2026-12-18T13:59:00.000Z");
		const one = landing({
			parked: { wakesAt, willCell: "PARKD1", willSince: since },
		});

		const landed = await landParked(one.given);

		expect(landed).toMatchObject({ parked: true, until: wakesAt });
		expect(one.wills).toEqual([
			{ session: SESSION, cell: "PARKD1", since, wakes_at: wakesAt },
		]);
		expect(one.did.slice(-3)).toEqual(["marker", "will", "park"]);
	});

	it("keeps no will where none travelled, with a timed wake or with none", async () => {
		const timed = landing({ parked: { wakesAt: "2026-12-18T18:00:00.000Z" } });
		const untimed = landing();

		await landParked(timed.given);
		await landParked(untimed.given);

		expect([timed.wills, untimed.wills]).toEqual([[], []]);
	});

	// A done file is text a fenced command could have written: a will
	// signed as another session's would be kept in the record as that
	// session's wake.
	it("lands awake where the will that travelled is signed by an address its presence doesn't name, asking its node for nothing more", async () => {
		const one = landing({
			parked: {
				wakesAt: "2026-12-18T18:00:00.000Z",
				willCell: "HU14ZQ",
				willSince: NOW - 60_000,
			},
		});

		const landed = await landParked(one.given);

		expect(refusal(landed)).toMatchObject({
			step: "presence",
			why: expect.stringContaining("signed by an address"),
		});
		expect(one.did).toEqual(["held", "warm", "read presence in its log"]);
	});

	it("lands awake where its will can't be kept, taking back what it laid", async () => {
		const one = landing({
			willKept: false,
			parked: {
				wakesAt: "2026-12-18T18:00:00.000Z",
				willCell: "PARKD1",
				willSince: NOW - 60_000,
			},
		});

		const landed = await landParked(one.given);

		expect(refusal(landed)).toMatchObject({
			step: "marker",
			why: expect.stringContaining("will"),
		});
		expect(
			one.did.slice(-6),
			"its hold is never parked on a wake nothing here would explain",
		).toEqual(["marker", "will", "unwill", "unmark", "unname", "absent"]);
	});

	it("lets the will it kept go where its node won't park its hold", async () => {
		const one = landing({
			park: no("the hold has a line waiting"),
			parked: {
				wakesAt: "2026-12-18T18:00:00.000Z",
				willCell: "PARKD1",
				willSince: NOW - 60_000,
			},
		});

		await landParked(one.given);

		expect(one.did.slice(-5)).toEqual([
			"park",
			"unwill",
			"unmark",
			"unname",
			"absent",
		]);
	});

	it("names its wake with the flags an awake pack was started with", async () => {
		const one = landing({ parked: { flags: ["--model", "opus"] } });

		await landParked(one.given);

		expect(one.named).toEqual([
			["pi", "--session", SESSION, "--model", "opus"],
		]);
	});

	// A sender that has lost its presence reads the marker alone.
	it("marks its park paused where the presence it says is paused", async () => {
		const one = landing({
			presence: { ...PRESENCE, paused: true },
		});

		await landParked(one.given);

		expect(one.markers).toMatchObject([{ session: SESSION, paused: true }]);
	});

	it("asks nothing more once its hold is parked", async () => {
		const one = landing();

		await landParked(one.given);

		expect(one.did.slice(-2), "its presence stays said, as a park's").toEqual([
			"marker",
			"park",
		]);
	});
});

describe("a parked landing refused before anything is asked of its node", () => {
	it.each<[string, Goes, string, string]>([
		[
			"a done file that doesn't say it left at rest",
			{ done: { session: SESSION } },
			"said",
			"doesn't say it left at rest",
		],
		[
			"a done file whose parked doesn't hold up",
			{ parked: { addresses: [] } },
			"said",
			"addresses",
		],
		[
			"an arrival whose record doesn't say it came whole",
			{ recordedWhole: false },
			"record",
			"doesn't say it came whole",
		],
		[
			"a copy of the session here that may answer its address",
			{ copyHere: true },
			"copy",
			"may answer its address",
		],
		[
			"a park its done file says began after this machine's clock now",
			{ parked: { parkedAt: "2026-12-18T15:00:00.001Z" } },
			"moment",
			"is after this machine's clock",
		],
		[
			"a marker here of this very park, which only an arrival started again finds",
			{ markedAt: "2026-12-18T14:00:00.000Z" },
			"again",
			"is its wake",
		],
		[
			"a cache carry that is refused",
			{ warm: [{ kind: "refused", why: "it is no cache carry" }] },
			"warm",
			"it is no cache carry",
		],
		[
			"a timed wake whose instant has come",
			{ parked: { wakesAt: "2026-12-18T15:00:00.000Z" } },
			"time",
			"wakes at once",
		],
		[
			"a log that wasn't found where it was placed",
			{ log: undefined },
			"log",
			"wasn't found",
		],
		[
			"a machine where a wake of it would not come back as itself",
			{ wakeStrays: "its machine keeps no record across a start" },
			"wake",
			"A wake of it here would not come back as itself: its machine keeps no record across a start, read of its log.",
		],
		[
			"a machine that names no worker socket",
			{ noNode: true },
			"hold",
			"names no worker socket",
		],
	])("lands awake on %s", async (_what, goes, step, why) => {
		const reads = ["held", "warm"];
		const one = landing(goes);

		const landed = await landParked(one.given);

		expect(refusal(landed)).toMatchObject({
			step,
			why: expect.stringContaining(why),
		});
		expect(
			one.did.filter((did) => !reads.includes(did)),
			"its node is asked for nothing it writes, and nothing is written or taken back",
		).toEqual([]);
	});

	// Two machines' defaults are one budget only between two worker
	// machines of one maker, and the node alone says so: on its answer
	// of the hold, read once and ahead of the carry that needs it.
	it.each<[string, Goes, boolean]>([
		[
			"says the machine it left was made by the one that made this",
			{ held: { ok: true, command: ARRIVAL, madeAlike: true } },
			true,
		],
		["says nothing of the machine it left", {}, false],
		[
			"doesn't say what its hold was started with",
			{ held: { ok: false, why: "this hold was not started by this node" } },
			false,
		],
		["isn't there to ask", { noNode: true }, false],
	])("lays its carry knowing its node %s", async (_what, goes, alike) => {
		const one = landing(goes);

		await landParked(one.given);

		expect(one.alikes).toEqual([alike]);
		expect(
			one.did.filter((did) => did === "held").length,
			"its node is asked of its hold once at most",
		).toBeLessThan(2);
	});

	it.each<[string, Goes]>([
		["that didn't come whole", { recordedWhole: false }],
		["beside a copy", { copyHere: true }],
		["parked after now", { parked: { parkedAt: "2026-12-19T00:00:00Z" } }],
		["started again", { markedAt: "2026-12-18T14:00:00.000Z" }],
	])("lays no cache carry for an arrival %s", async (_what, goes) => {
		const one = landing(goes);

		await landParked(one.given);

		expect(one.did).toEqual([]);
	});

	it.each<[string, Goes]>([
		[
			"beside a marker an earlier park of it left here",
			{ markedAt: "2026-12-17T09:00:00.000Z" },
		],
		[
			"a session whose park began at this machine's clock now",
			{ parked: { parkedAt: new Date(NOW).toISOString() } },
		],
	])("parks %s", async (_what, goes) => {
		const landed = await landParked(landing(goes).given);

		expect(landed).toMatchObject({ parked: true });
	});

	it("looks again for a carry that hasn't landed whole, and lays it once it has", async () => {
		const lacking: WarmLaid = { kind: "lacking", file: "x.warm.json.gz" };
		const one = landing({ warm: [lacking, lacking] });

		const landed = await landParked(one.given);

		expect(landed).toMatchObject({ parked: true });
		expect(one.did.slice(1, 6)).toEqual([
			"warm",
			`sleep ${WARM_LOOKS_EVERY_MS}`,
			"warm",
			`sleep ${WARM_LOOKS_EVERY_MS}`,
			"warm",
		]);
	});

	it("gives up on a carry that never lands whole, and lands awake", async () => {
		const lacking: WarmLaid = { kind: "lacking", file: "x.warm.json.gz" };
		const looks = WARM_AWAITED_MS / WARM_LOOKS_EVERY_MS;
		const one = landing({
			warm: Array.from({ length: looks + 5 }, () => lacking),
		});

		const landed = await landParked(one.given);

		expect(refusal(landed)).toMatchObject({
			step: "warm",
			why: expect.stringContaining("x.warm.json.gz"),
		});
		expect(
			one.did.filter((did) => did === "warm").length,
			"it looked for as long as it waits, and once more",
		).toBe(looks + 1);
	});
});

describe("a parked landing refused by its node, or as it writes", () => {
	it("parks the hold its node says is this session's own", async () => {
		const one = landing({
			held: { ok: true, command: ARRIVAL, ownSession: SESSION },
		});

		expect(await landParked(one.given)).toMatchObject({ parked: true });
	});

	it("parks a hold started with no word of who carried it", async () => {
		const one = landing({ held: { ok: true, command: ARRIVAL.slice(0, 7) } });

		expect(await landParked(one.given)).toMatchObject({ parked: true });
	});

	it("parks no hold that wasn't started as this session's arrival", async () => {
		const others: Goes[] = [
			// A session's own hold, the landing asked from inside it.
			{ held: { ok: true, command: ["pi", "--session", "01a19111-pi-asker"] } },
			// Another session's arrival, another hypha's, one from another machine.
			{ held: { ok: true, command: arrivalWith(6, "01a19111-pi-other") } },
			{ held: { ok: true, command: arrivalWith(4, "QEST-20261218-OTHER1") } },
			{ held: { ok: true, command: arrivalWith(5, "kestrel") } },
			// Another's arrival whose last words, who carried it and why,
			// are said as this one's hypha, machine and session.
			{
				held: {
					ok: true,
					command: [
						...ARRIVAL.slice(0, 4),
						"QEST-20261218-OTHER1",
						"kestrel",
						QUEST,
						"osprey",
						SESSION,
					],
				},
			},
			// The same words, but no arrival.
			{ held: { ok: true, command: ["echo", QUEST, "osprey", SESSION] } },
			// An arrival's words, in a hold its node says is another session's own.
			{
				held: { ok: true, command: ARRIVAL, ownSession: "01a19111-pi-asker" },
			},
			{ held: { ok: false, why: "this hold was not started by this node" } },
		];

		for (const goes of others) {
			const one = landing(goes);
			const landed = await landParked(one.given);

			expect(refusal(landed), JSON.stringify(goes.held)).toMatchObject({
				step: "hold",
			});
			expect(one.did, "no presence is said for it, and nothing parked").toEqual(
				["held", "warm"],
			);
		}
	});

	it("lands awake where its log keeps no presence it last said, saying nothing to its node", async () => {
		const one = landing({ presence: undefined });

		const landed = await landParked(one.given);

		expect(refusal(landed)).toMatchObject({
			step: "presence",
			why: expect.stringContaining("keeps no presence it last said on osprey"),
		});
		expect(one.did).toEqual(["held", "warm", "read presence in its log"]);
	});

	it("lands awake where its node refuses its presence, with nothing to take back", async () => {
		const one = landing({
			present: no("a session living or parked here or elsewhere"),
		});

		const landed = await landParked(one.given);

		expect(landed).toEqual({
			parked: false,
			step: "presence",
			why: "Its node refused its presence: a session living or parked here or elsewhere.",
		});
		expect(one.did.slice(-1), "it named and marked nothing").toEqual([
			"presence",
		]);
	});

	it.each<[string, Record<string, unknown>]>([
		["no address", { session: SESSION, state: "parked" }],
		["an empty list of them", { ...PRESENCE, addresses: [] }],
		["one that is no word", { ...PRESENCE, addresses: ["PARKD1", 7] }],
	])(
		"lands awake where the presence its log keeps names %s",
		async (_what, presence) => {
			const one = landing({ presence });

			const landed = await landParked(one.given);

			expect(refusal(landed)).toMatchObject({
				step: "presence",
				why: expect.stringContaining("names no address"),
			});
			expect(one.did.slice(-1), "and says none to its node").toEqual([
				"read presence in its log",
			]);
		},
	);

	it("lands awake where its node won't name its wake, with nothing to take back", async () => {
		const one = landing({ name: no("no hold of this node's") });

		const landed = await landParked(one.given);

		expect(refusal(landed)).toMatchObject({
			step: "named",
			why: expect.stringContaining("no hold of this node's"),
		});
		expect(
			one.did.slice(-2),
			"but the presence it said, which is let go for its pi to say its own",
		).toEqual(["name", "absent"]);
	});

	it("takes its naming back where its marker can't be written", async () => {
		const one = landing({
			mark: () => {
				throw new Error("EACCES: the state folder is another's");
			},
		});

		const landed = await landParked(one.given);

		expect(landed).toEqual({
			parked: false,
			step: "marker",
			why: "Its park's marker couldn't be written: EACCES: the state folder is another's.",
		});
		expect(
			one.did.slice(-5),
			"what may be half written goes, and a wake starts nothing of its own",
		).toEqual(["name", "marker", "unmark", "unname", "absent"]);
	});

	it("takes its marker and its naming back where its node won't park its hold", async () => {
		const one = landing({ park: no("the hold has a line waiting") });

		const landed = await landParked(one.given);

		expect(landed).toEqual({
			parked: false,
			step: "park",
			why: "Its node didn't mark its hold parked: the hold has a line waiting.",
		});
		expect(
			one.did.slice(-4),
			"its pi then starts on a session nothing says is parked",
		).toEqual(["park", "unmark", "unname", "absent"]);
	});

	it("keeps its wake named where its node never said whether it parked its hold", async () => {
		const one = landing({
			park: {
				ok: false,
				why: "its node didn't answer in 10 s",
				unanswered: true,
			},
		});

		const landed = await landParked(one.given);

		expect(refusal(landed)).toMatchObject({
			step: "park",
			why: expect.stringContaining("stays named"),
		});
		expect(
			one.did.slice(-3),
			"a hold marked after all is parked by its pi's next exit, and its wake must start this session, not the arrival again",
		).toEqual(["park", "unmark", "absent"]);
	});

	it("says what it couldn't take back, so a session found resting unheard is explained", async () => {
		const one = landing({
			park: no("no answer in time"),
			unmark: () => {
				throw new Error("EROFS");
			},
			unname: no("gone"),
		});

		const landed = await landParked(one.given);

		expect(landed).toMatchObject({
			parked: false,
			step: "park",
			left: [
				"its park's marker: EROFS",
				"what a wake starts its hold with: gone",
			],
		});
	});

	it("names the step a throw came from, and takes back what was laid by then", async () => {
		const one = landing({
			asParked: () => {
				throw new Error("the socket closed");
			},
		});

		const landed = await landParked(one.given);

		expect(landed).toEqual({
			parked: false,
			step: "park",
			why: "the socket closed",
		});
		expect(one.did.slice(-3)).toEqual(["unmark", "unname", "absent"]);
	});
});
