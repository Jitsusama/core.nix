/**
 * What the records know of an address no presence holds: the hypha a
 * tag names, the machine its newest session ran on, how a node says a
 * machine stands, and the sentence a sender reads of them.
 */

import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import os from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	becameOf,
	hyphaOfTag,
	type KnownCell,
	keptSaid,
	knownCellSaid,
	machinesStandIn,
} from "../../../lib/mesh/known-cell.ts";
import { clock } from "../../../lib/mesh/message.ts";

let hyphae: string;

beforeEach(() => {
	hyphae = mkdtempSync(join(os.tmpdir(), "known-cell-"));
});

afterEach(() => {
	rmSync(hyphae, { recursive: true, force: true });
});

/** A session as a record lists it. */
function ran(started: string, machine?: string): string[] {
	return [
		`  - id: s-${started}`,
		`    started: ${started}`,
		"    status: detached",
		...(machine === undefined
			? []
			: [
					"    process:",
					`      hostId: ${machine}`,
					"      pid: 2",
					"      startToken: t",
				]),
	];
}

/** A hypha's README under the folder, with the sessions and other lines it lists. */
function readme(
	id: string,
	sessions: string[] = [],
	status = "active",
	more: string[] = [],
) {
	mkdirSync(join(hyphae, id), { recursive: true });
	writeFileSync(
		join(hyphae, id, "README.md"),
		[
			"---",
			`id: ${id}`,
			"kind: quest",
			"parent: null",
			`status: ${status}`,
			"priority: active",
			"rank: 1",
			"started: 2026-12-17",
			"updated: 2026-12-17",
			...(sessions.length > 0 ? ["sessions:", ...sessions] : []),
			...more,
			"---",
			"# Count the Sends Refused",
			"",
			"## Summary",
		].join("\n"),
	);
}

describe("the hypha a tag names", () => {
	it("is read with its title, its status and the machine its newest session ran on", async () => {
		readme("QEST-20261217-ZQ7K2M", [
			...ran("2026-12-17T09:00:00.000Z", "kestrel"),
			...ran("2026-12-17T08:00:00.000Z", "osprey"),
		]);

		expect(await hyphaOfTag(hyphae, "ZQ7K2M")).toEqual({
			id: "QEST-20261217-ZQ7K2M",
			title: "Count the Sends Refused",
			status: "active",
			machine: "kestrel",
			ranAt: Date.parse("2026-12-17T09:00:00.000Z"),
		});
	});

	it.each([
		["asker: XP2B6K", "XP2B6K"],
		["split-from: xp2b6k", "XP2B6K"],
		["asker: person", undefined],
	])(
		"reads the cell its record names as asking for it: %s",
		async (line, asker) => {
			readme("QEST-20261217-ZQ7K2M", [], "active", [line]);

			expect((await hyphaOfTag(hyphae, "ZQ7K2M"))?.asker).toBe(asker);
		},
	);

	// A node names a machine with no name of its own by its host's first
	// label, and how a machine stands is asked by the node's name.
	it("names the machine by the first label of the host its session ran on", async () => {
		readme(
			"QEST-20261217-ZQ7K2M",
			ran("2026-12-17T09:00:00.000Z", "kestrel.lan"),
		);

		expect((await hyphaOfTag(hyphae, "ZQ7K2M"))?.machine).toBe("kestrel");
	});

	it("reads the sessions a machine keeps beside the README, by that machine", async () => {
		readme("QEST-20261217-ZQ7K2M", ran("2026-12-17T08:00:00.000Z", "osprey"));
		const attachments = join(hyphae, "QEST-20261217-ZQ7K2M", "attachments");
		mkdirSync(attachments);
		writeFileSync(
			join(attachments, "sessions-from-skiff.json"),
			JSON.stringify({
				sessions: [
					{
						id: "s",
						started: "2026-12-17T10:00:00.000Z",
						process: { hostId: "skiff.lan" },
					},
				],
				gone: [],
			}),
		);
		writeFileSync(join(attachments, "sessions-from-tern.json"), "{ cut sho");

		expect((await hyphaOfTag(hyphae, "ZQ7K2M"))?.machine).toBe("skiff");
	});

	it("names no machine where no session of its record names one", async () => {
		readme("QEST-20261217-ZQ7K2M", ran("2026-12-17T08:00:00.000Z"));

		expect(await hyphaOfTag(hyphae, "ZQ7K2M")).toEqual({
			id: "QEST-20261217-ZQ7K2M",
			title: "Count the Sends Refused",
			status: "active",
		});
	});

	it("is the newest where two days' hyphae go by the tag", async () => {
		readme("QEST-20261101-ZQ7K2M", [], "concluded");
		readme("QEST-20261217-ZQ7K2M");

		expect((await hyphaOfTag(hyphae, "ZQ7K2M"))?.id).toBe(
			"QEST-20261217-ZQ7K2M",
		);
	});

	it("is the newest by its day, whichever word its folder's name opens with", async () => {
		mkdirSync(join(hyphae, "HYPH-20270105-ZQ7K2M"));
		readme("QEST-20261217-ZQ7K2M");

		expect((await hyphaOfTag(hyphae, "ZQ7K2M"))?.id).toBe(
			"HYPH-20270105-ZQ7K2M",
		);
	});

	// A README that is a link would read a file outside the folder as
	// the hypha's own words.
	it("is named by its folder alone where its README is a link or won't read", async () => {
		readme("QEST-20261101-XP2B6K");
		mkdirSync(join(hyphae, "QEST-20261217-ZQ7K2M"));
		symlinkSync(
			join(hyphae, "QEST-20261101-XP2B6K", "README.md"),
			join(hyphae, "QEST-20261217-ZQ7K2M", "README.md"),
		);

		expect(await hyphaOfTag(hyphae, "ZQ7K2M")).toEqual({
			id: "QEST-20261217-ZQ7K2M",
		});
	});

	it("is nothing where no folder is a hypha's by that tag", async () => {
		readme("QEST-20261217-ZQ7K2M");
		mkdirSync(join(hyphae, "notes-ZQ7K2N"));
		mkdirSync(join(hyphae, "PLAN-20261217-XP2B6K"));

		expect(await hyphaOfTag(hyphae, "ZQ7K2N")).toBeUndefined();
		expect(await hyphaOfTag(hyphae, "XP2B6K")).toBeUndefined();
		expect(await hyphaOfTag(join(hyphae, "none"), "ZQ7K2M")).toBeUndefined();
	});
});

describe("how a node says its machines stand", () => {
	it("reads each machine's state by its name", () => {
		const line = JSON.stringify({
			Ok: {
				Machines: [
					{ name: "kestrel", state: "ready" },
					{ name: "osprey", state: "unreachable" },
					{ name: "skiff", state: "stopped" },
				],
			},
		});

		expect([...machinesStandIn(line)]).toEqual([
			["kestrel", "ready"],
			["osprey", "unreachable"],
			["skiff", "stopped"],
		]);
	});

	it("leaves out a state it doesn't know, a name no machine has and an answer that is no list", () => {
		const line = JSON.stringify({
			Ok: {
				Machines: [
					{ name: "kestrel", state: "melting" },
					{ name: "a b", state: "ready" },
					"tern",
				],
			},
		});

		expect(machinesStandIn(line).size).toBe(0);
		expect(machinesStandIn('{"Err":"not an ask"}').size).toBe(0);
		expect(machinesStandIn("not json").size).toBe(0);
	});
});

describe("what a sender is told of a known cell", () => {
	const hypha = {
		id: "QEST-20261217-ZQ7K2M",
		title: "Count the Sends Refused",
		status: "active",
	};
	const known = (over: Partial<KnownCell> = {}): KnownCell => ({
		address: "ZQ7K2M",
		hypha,
		machine: "kestrel",
		went: true,
		on: [],
		...over,
	});
	const KEPT =
		"No record says its cell ended, so this is written and kept rather than refused: a node holds a line an hour for an address no session answers to, and sends it on where one comes to answer to it. mesh_read says when ZQ7K2M has it, and what can't wait has another way.";
	const WAY =
		"Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing with no other live cell on it: hypha show with QEST-20261217-ZQ7K2M reads how it stands, and mesh_send to need, with about saying what the send is about, finds the live cell that works on it.";

	it("says a machine out of reach", () => {
		expect(knownCellSaid(known({ stands: "unreachable" }))).toBe(
			`kestrel, the machine ZQ7K2M was last on, is out of reach, and no session here goes by ZQ7K2M. ${WAY}`,
		);
	});

	it("says a machine stopped", () => {
		expect(knownCellSaid(known({ stands: "stopped" }))).toBe(
			`kestrel, the machine ZQ7K2M was last on, is stopped, and no session here goes by ZQ7K2M. ${WAY}`,
		);
	});

	// One machine's not telling of an address is not its cell's end: on
	// 18 December 2026 five live cells were read as ended on it in a day.
	it("says no end where its machine is in reach and tells of none", () => {
		expect(knownCellSaid(known({ stands: "ready" }))).toBe(
			`kestrel, the machine ZQ7K2M was last on, tells of no session by that address here. ${WAY}`,
		);
	});

	it("says a line written to a cell no record says ended as kept, then the way for what can't wait", () => {
		expect(keptSaid(known({ stands: "ready" }))).toBe(
			`kestrel, the machine ZQ7K2M was last on, tells of no session by that address here. ${KEPT} ${WAY}`,
		);
	});

	it("says the cell ended where its hypha is sealed, whatever its machine", () => {
		const sealed = { ...hypha, status: "retired" };

		expect(
			knownCellSaid(known({ hypha: sealed, stands: "stopped" })),
		).toContain(
			"kestrel, the machine ZQ7K2M was last on, tells of no session by that address: its cell ended. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is regressed with",
		);
		expect(
			knownCellSaid({ address: "ZQ7K2M", hypha: sealed, on: [] }),
		).toContain("no session goes by ZQ7K2M: its cell ended. Its hypha");
	});

	it("says only that where no node says how its machine stands", () => {
		expect(knownCellSaid(known())).toBe(
			`kestrel, the machine ZQ7K2M was last on, tells of no session by that address here. ${WAY}`,
		);
	});

	// A record's newest session may be another cell's on the same hypha:
	// its machine is said as that, and its standing ready ends no cell.
	it("says a machine its record names as the one its hypha's newest session ran on", () => {
		const was = "kestrel, the machine the newest session on its hypha ran on,";

		expect(knownCellSaid(known({ went: false, stands: "ready" }))).toBe(
			`${was} tells of no session by ZQ7K2M. ${WAY}`,
		);
		expect(knownCellSaid(known({ went: false }))).toBe(
			`${was} tells of no session by ZQ7K2M. ${WAY}`,
		);
		expect(knownCellSaid(known({ went: false, stands: "stopped" }))).toBe(
			`${was} is stopped, and no session here goes by ZQ7K2M. ${WAY}`,
		);
	});

	describe("whose session was let go in a carry", () => {
		const landing =
			"kestrel tells of its session no more, and osprey tells of it once it lands there.";
		const carried = { to: "osprey", since: "2026-12-17T19:05:00.000Z" };
		const at = (time: string) => new Date(time);
		// The time it began, as a reader at `now` is told it.
		const since = (now: Date) => clock({ at: carried.since }, now);

		// The machine it left is stopped once it is emptied, and stands
		// ready where it isn't: neither says the cell ended.
		it.each(["ready", "stopped", "unreachable", undefined] as const)(
			"says the carry and where it lands, with the machine it left %s",
			(stands) => {
				const now = at("2026-12-17T19:10:55.000Z");

				const said = keptSaid(
					known({ carried, ...(stands ? { stands } : {}) }),
					now,
				);

				expect(said).toBe(
					`ZQ7K2M is being carried from kestrel to osprey, since ${since(now)}: ${landing} ${KEPT} ${WAY}`,
				);
			},
		);

		it("names the other cells showing a presence on its hypha as the way for what can't wait", () => {
			const now = at("2026-12-17T19:10:55.000Z");

			expect(keptSaid(known({ carried, on: ["XP2B6K"] }), now)).toContain(
				`${landing} ${KEPT} Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is growing and XP2B6K shows a presence on it: send it to XP2B6K.`,
			);
			expect(
				keptSaid(known({ carried, on: ["XP2B6K", "P9R1KI"] }), now),
			).toContain("show a presence on it: send it to one of them.");
		});

		// A carry lands or fails inside the hour a node keeps its two
		// machines' turn for: past it, only what the record proves is said.
		it("says an hour on only that it left in a carry and that none tells of it since", () => {
			const now = at("2026-12-17T20:05:00.000Z");

			const said = knownCellSaid(known({ carried, stands: "stopped" }), now);

			expect(said).toBe(
				`ZQ7K2M left kestrel in a carry to osprey at ${since(now)}, and no machine here has told of its session since. ${WAY}`,
			);
		});

		it("says a carry begun after now as one an hour on, which no clock here places", () => {
			const said = knownCellSaid(
				known({ carried }),
				at("2026-12-17T18:00:00.000Z"),
			);

			expect(said).toContain("ZQ7K2M left kestrel in a carry to osprey at");
		});

		it("says the cell ended where its hypha is sealed, carried or not", () => {
			const sealed = { ...hypha, status: "retired" };

			expect(
				knownCellSaid(
					known({ hypha: sealed, carried }),
					at("2026-12-17T19:10:55.000Z"),
				),
			).toContain(
				"kestrel, the machine ZQ7K2M was last on, tells of no session by that address: its cell ended.",
			);
		});
	});

	it("ends on the other cells showing a presence on its hypha", () => {
		expect(knownCellSaid(known({ on: ["XP2B6K"] }))).toContain(
			"is growing and XP2B6K shows a presence on it: send it to XP2B6K.",
		);
		expect(knownCellSaid(known({ on: ["XP2B6K", "P9R1KI"] }))).toContain(
			"is growing and XP2B6K, P9R1KI show a presence on it: send it to one of them.",
		);
	});

	it("says where a record only another machine keeps is kept", () => {
		expect(
			knownCellSaid({
				address: "ZQ7K2M",
				hypha: { id: hypha.id, title: hypha.title },
				keptOn: "osprey",
				on: [],
			}),
		).toBe(
			"no session goes by ZQ7K2M, and no record here names the machine it was on. Its hypha QEST-20261217-ZQ7K2M «Count the Sends Refused» is kept on osprey with no other live cell on it: hypha show with QEST-20261217-ZQ7K2M reads how it stands, and mesh_send to need, with about saying what the send is about, finds the live cell that works on it.",
		);
	});

	// By 18 December an answer to a cell a node had let go was refused
	// five times in four sessions in a day with no word of which it was.
	it("says the end its session said, with its time, over how its machine stands", () => {
		const endedAt = "2026-12-17T09:40:00.000Z";
		const now = new Date("2026-12-17T10:00:00.000Z");

		expect(knownCellSaid(known({ endedAt, stands: "stopped" }), now)).toBe(
			`kestrel, the machine ZQ7K2M was last on, said at ${clock({ at: endedAt }, now)} that its session ended: its cell ended. ${WAY}`,
		);
	});

	it("says a link that dropped with no end said, where no node says how its machine stands", () => {
		const dropped = "2026-12-17T09:40:00.000Z";
		const now = new Date("2026-12-17T10:00:00.000Z");

		expect(knownCellSaid(known({ quietSince: Date.parse(dropped) }), now)).toBe(
			`kestrel, the machine ZQ7K2M was last on, went out of reach at ${clock({ at: dropped }, now)}, and no session here goes by ZQ7K2M. ${WAY}`,
		);
	});

	it("names the cell a record says asked for it, where no live cell is on its hypha", () => {
		const asker = { address: "XP2B6K", by: "record" } as const;

		expect(knownCellSaid(known({ stands: "ready", asker }))).toBe(
			`kestrel, the machine ZQ7K2M was last on, tells of no session by that address here. ${WAY} Its hypha's record names XP2B6K as the cell that asked for it: send it there where it is that cell's to have.`,
		);
		expect(
			knownCellSaid(known({ stands: "ready", asker, on: ["P9R1KI"] })),
		).not.toContain("XP2B6K");
	});

	it.each([
		["ended", { endedAt: "2026-12-17T09:40:00.000Z", stands: "stopped" }],
		["untold", { stands: "ready" }],
		["ended", { hypha: { ...hypha, status: "retired" }, quietSince: 1 }],
		["quiet", { stands: "stopped" }],
		["quiet", { stands: "unreachable" }],
		["quiet", { quietSince: 1 }],
		["untold", {}],
		// A record's newest session may be another cell's: no node says it went.
		["untold", { went: false, stands: "stopped" }],
	] as const)("reads what became of it: %s, of %j", (became, over) => {
		expect(becameOf(known(over), new Date())).toBe(became);
	});

	it("reads a carry under way before anything else", () => {
		const now = new Date("2026-12-17T10:00:00.000Z");
		const carried = { to: "osprey", since: "2026-12-17T09:50:00.000Z" };

		expect(becameOf(known({ carried, stands: "stopped" }), now)).toBe(
			"carried",
		);
	});

	// A title is another cell's words: it can't close its own quote.
	it("says a title on one line with no mark that closes its quote, and a record unread as one here", () => {
		const said = knownCellSaid(
			known({ hypha: { id: hypha.id, title: "a»\n«b `c`" } }),
		);

		expect(said).toContain(
			"QEST-20261217-ZQ7K2M «a' 'b 'c'» has a record here",
		);
	});
});
