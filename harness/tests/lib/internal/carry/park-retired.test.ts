/**
 * The park a session packed where it lay parked leaves on the
 * machine it left, retired by `pi-carry settle HYPHA --retire ID`
 * (lib/internal/carry/park-retired.ts): the marker the pack read
 * and what lay beside it go, a park made since stays, the word is
 * safe run twice, and it says one line and ends 0 unless a marker
 * stands that it could neither retire nor rightly keep.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	doneFileOf,
	handoverOf,
} from "../../../../lib/internal/carry/handover.ts";
import {
	type ParkLine,
	type RetiresAt,
	retireAnswered,
} from "../../../../lib/internal/carry/park-retired.ts";
import {
	markParked,
	parkedPath,
} from "../../../../lib/internal/session/park-marker.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => {
	for (const one of made) {
		// A folder a case made unwritable is opened again to be removed.
		try {
			chmodSync(join(one, "park", "parked"), 0o755);
		} catch {
			// Not one of those.
		}
	}
	removeAll(made);
});

const HYPHA = "QEST-20261218-RETIRE";
const SESSION = "01a19111-retired";
const MACHINE = "kestrel";
const PACKED = "2026-12-18T14:00:00.000Z";
const SINCE = "2026-12-18T15:00:00.000Z";
/** When its node laid the claim on the park made at {@link PACKED}, as a node writes a time. */
const CLAIMED = "2026-12-18T14:20:00.123456789Z";
/** This machine's clock as the retire runs, after all of those. */
const NOW = Date.parse("2026-12-18T17:00:00.000Z");

type Said = ParkLine | { kind: "failed"; why: string };

/**
 * The machine a session packed parked at {@link PACKED} left: its
 * done file saying so, its marker made at `parkedAt` (none where
 * undefined), and its cache carry, pending warms and timed wake's
 * note beside it.
 */
/** The session's done file as its pack wrote it, saying `over` too. */
const doneSaying = (over: Record<string, unknown> = {}): string =>
	JSON.stringify({
		session: SESSION,
		quest: HYPHA,
		cwd: "~",
		trees: [],
		landsParked: true,
		parked: { parkedAt: PACKED },
		...over,
	});

function left(parkedAt: string | null = PACKED) {
	const root = folder(made, "left");
	const workspaces = join(root, "scratch");
	const from = {
		park: join(root, "park"),
		warming: join(root, "warming"),
		pending: join(root, "pending"),
		flow: join(root, "flow"),
	};
	const done = doneFileOf(handoverOf(workspaces, HYPHA, MACHINE), SESSION);
	mkdirSync(dirname(done), { recursive: true });
	writeFileSync(
		done,
		doneSaying({ parked: { addresses: ["RETIRE"], parkedAt: PACKED } }),
	);
	if (parkedAt !== null) {
		markParked(
			{
				session: SESSION,
				sessionFile: join(root, "its.jsonl"),
				cwd: root,
				addresses: ["RETIRE"],
				parkedAt,
				pid: 2,
				wake: "",
			},
			from.park,
		);
	}
	const beside = [
		join(from.warming, `${SESSION}.json.gz`),
		join(from.pending, `${SESSION}.jsonl`),
		join(from.flow, "wakes", `${SESSION}.json`),
	];
	for (const file of beside) {
		mkdirSync(dirname(file), { recursive: true });
		writeFileSync(file, "kept while it slept\n");
	}
	const at: RetiresAt = {
		workspaces,
		names: {
			hostname: MACHINE,
			kept: MACHINE,
			recordAt: "/state/mycelium/machine",
			keptAt: "/kept/name",
		},
		from,
		self: 4242,
		now: () => NOW,
	};
	const said: Said[] = [];
	const retires = (words: Parameters<typeof retireAnswered>[1] = {}) =>
		retireAnswered(
			["settle", HYPHA],
			{ retire: [SESSION], ...words },
			(line) => said.push(line),
			at,
		);
	const marker = parkedPath(SESSION, from.park);
	return { from, done, at, said, retires, marker, beside };
}

/**
 * That a retire ended 1 for `one`, saying its session still reads
 * as parked here, with the marker standing and nothing beside it
 * taken; `heard` says what its node hears by that.
 */
function heldUnretired(
	code: number | undefined,
	one: Pick<ReturnType<typeof left>, "said" | "marker" | "beside">,
	heard: string,
): void {
	expect(code, heard).toBe(1);
	expect(
		(one.said.at(-1) as ParkLine).why,
		"it says the session still reads as parked here",
	).toContain("still reads as parked on this machine");
	expect(existsSync(one.marker), "the marker stands").toBe(true);
	expect(
		one.beside.filter((file) => !existsSync(file)),
		"and nothing beside it was taken",
	).toEqual([]);
}

describe("the park a packed session left, retired", () => {
	it("takes the marker the pack read, its cache carry, its pending warms and its timed wake's note, and says so", () => {
		const { retires, said, marker, beside, from } = left();

		const code = retires();

		expect(code, "it ends well").toBe(0);
		expect(said, "one line, saying it is retired").toEqual([
			{ kind: "park", session: SESSION, did: "retired" },
		]);
		expect(existsSync(marker), "the marker is gone").toBe(false);
		expect(
			beside.filter((file) => existsSync(file)),
			"and nothing kept while it slept stays",
		).toEqual([]);
		expect(
			readdirSync(join(from.park, "parked")).filter((name) =>
				name.endsWith(".clearing"),
			),
			"with no marker left set aside",
		).toEqual([]);
	});

	it("says kept and ends well when run again, having nothing left to retire", () => {
		const { retires, said } = left();
		retires();

		const code = retires();

		expect(code, "the second run ends well too").toBe(0);
		expect(said.at(-1), "and says nothing of it is parked here").toMatchObject({
			kind: "park",
			session: SESSION,
			did: "kept",
		});
		expect(
			(said.at(-1) as ParkLine).why,
			"naming the park it looked for",
		).toContain(PACKED);
	});

	it("keeps the park of a session that came back and parked here again, with all that lies beside it", () => {
		const { retires, said, marker, beside } = left(SINCE);

		const code = retires();

		expect(code, "keeping it is no failure").toBe(0);
		expect(said.at(-1), "it says the park is kept").toMatchObject({
			kind: "park",
			did: "kept",
		});
		expect(existsSync(marker), "the newer marker stands").toBe(true);
		expect(
			beside.filter((file) => !existsSync(file)),
			"and its carry, warms and wake are its own still",
		).toEqual([]);
	});

	it.each([
		["says no park was packed", { landsParked: undefined, parked: undefined }],
		[
			"is another session's, written under this one's name",
			{ session: "01a19111-another" },
		],
		["is another hypha's", { quest: "QEST-20261218-OTHERS" }],
	])(
		"ends 1, keeping a marker that stands, where the done file %s",
		(_what, said) => {
			const { retires, said: lines, marker, done, beside } = left();
			writeFileSync(done, doneSaying(said));

			const code = retires();

			expect(code, "its node hears that a park stands unretired").toBe(1);
			expect(lines.at(-1), "it says it kept the park").toMatchObject({
				kind: "park",
				did: "kept",
			});
			expect(existsSync(marker), "the marker stands").toBe(true);
			expect(
				beside.filter((file) => !existsSync(file)),
				"with all that lies beside it",
			).toEqual([]);
		},
	);

	it("believes each of those done files as a handover, so only whose it is refuses it", () => {
		const { retires, marker, done } = left();
		writeFileSync(done, doneSaying());

		const code = retires();

		expect(code, "the same file under its own session and hypha").toBe(0);
		expect(existsSync(marker), "retires the park").toBe(false);
	});

	describe("told when its node laid its claim on the park", () => {
		it("retires the park made before the claim, with no done file here to read", () => {
			const { retires, said, marker, done, beside } = left();
			rmSync(done);

			const code = retires({ "claimed-at": CLAIMED });

			expect(code, "it ends well").toBe(0);
			expect(said.at(-1), "saying it is retired").toEqual({
				kind: "park",
				session: SESSION,
				did: "retired",
			});
			expect(existsSync(marker), "the marker is gone").toBe(false);
			expect(
				beside.filter((file) => existsSync(file)),
				"with what lay beside it",
			).toEqual([]);
		});

		it("retires a park made in the claim's own millisecond", () => {
			const { retires, marker } = left("2026-12-18T14:20:00.123Z");

			const code = retires({ "claimed-at": CLAIMED });

			expect(code, "it ends well").toBe(0);
			expect(
				existsSync(marker),
				"a park is made at or before its claim, never after",
			).toBe(false);
		});

		it("retires the claimed park over a done file that names another moment", () => {
			const { retires, marker, done } = left();
			writeFileSync(done, doneSaying({ parked: { parkedAt: SINCE } }));

			const code = retires({ "claimed-at": CLAIMED });

			expect(code, "it ends well").toBe(0);
			expect(
				existsSync(marker),
				"the park its node claimed is retired, whatever the file says",
			).toBe(false);
		});

		it("keeps a park made after the claim, though a done file names that park's own moment", () => {
			const { retires, said, marker, done, beside } = left(SINCE);
			// What a fenced command would write to have a standing park retired.
			writeFileSync(done, doneSaying({ parked: { parkedAt: SINCE } }));

			const code = retires({ "claimed-at": CLAIMED });

			expect(code, "keeping it is no failure").toBe(0);
			expect(said.at(-1), "it says the park is kept").toMatchObject({
				kind: "park",
				did: "kept",
			});
			expect(
				(said.at(-1) as ParkLine).why,
				"as one made after the claim its node names",
			).toContain(CLAIMED);
			expect(existsSync(marker), "the later park stands").toBe(true);
			expect(
				beside.filter((file) => !existsSync(file)),
				"with all that lies beside it",
			).toEqual([]);
		});

		it.each([
			["the millisecond after the claim", "2026-12-18T14:20:00.124Z", CLAIMED],
			[
				"in a millisecond the claim's finer time only rounds up to",
				"2026-12-18T14:20:00.124Z",
				"2026-12-18T14:20:00.123999999Z",
			],
		])("keeps a park made %s", (_what, parkedAt, claimed) => {
			const { retires, marker, beside } = left(parkedAt);

			const code = retires({ "claimed-at": claimed });

			expect(code, "keeping it is no failure").toBe(0);
			expect(existsSync(marker), "the later park stands").toBe(true);
			expect(
				beside.filter((file) => !existsSync(file)),
				"with all that lies beside it",
			).toEqual([]);
		});

		it("says which claim it looked by, where no marker of this boot stands", () => {
			const { retires, said } = left(null);

			const code = retires({ "claimed-at": CLAIMED });

			expect(code, "nothing to do is no failure").toBe(0);
			expect(
				(said.at(-1) as ParkLine).why,
				"naming the claim its node told it",
			).toContain(CLAIMED);
		});

		it.each([
			["whose moment reads as no time", "lately", CLAIMED],
			[
				"made, by its own word, after this machine's clock now",
				"2026-12-18T17:00:00.001Z",
				CLAIMED,
			],
			[
				"where the claim itself reads as laid after this machine's clock now",
				PACKED,
				"2026-12-18T17:00:00.001Z",
			],
		])("ends 1, keeping a marker %s", (_what, parkedAt, claimed) => {
			const one = left(parkedAt);

			const code = one.retires({ "claimed-at": claimed });

			heldUnretired(code, one, "its node hears that a park stands unjudged");
		});

		it("ends 1, keeping a marker that names no moment at all", () => {
			const { retires, marker, from } = left();
			const unsaid = {
				session: SESSION,
				sessionFile: "/its.jsonl",
				cwd: "/",
				addresses: ["RETIRE"],
				pid: 2,
				wake: "",
			};
			// As a writer that left the moment out would have marked it.
			markParked(unsaid as never, from.park);

			const code = retires({ "claimed-at": CLAIMED });

			expect(code, "its node hears that a park stands unjudged").toBe(1);
			expect(existsSync(marker), "the marker stands").toBe(true);
		});

		it("needs no word of which handover is this machine's own", () => {
			const { at, said, marker } = left();

			const code = retireAnswered(
				["settle", HYPHA],
				{ retire: [SESSION], "claimed-at": CLAIMED },
				(line) => said.push(line),
				{
					...at,
					names: { ...at.names, hostname: "unnamed", kept: undefined },
				},
			);

			expect(code, "nothing of the handover is read").toBe(0);
			expect(existsSync(marker), "and the park is retired").toBe(false);
		});
	});

	it("ends 1 where no done file is there to say which park was packed, and a marker stands", () => {
		const { retires, marker, done } = left();
		rmSync(done);

		const code = retires();

		expect(code, "its node hears that a park stands unretired").toBe(1);
		expect(existsSync(marker), "the marker stands").toBe(true);
	});

	it("ends well where neither a marker nor a done file says anything of a park", () => {
		const { retires, said, done } = left(null);
		rmSync(done);

		const code = retires();

		expect(code, "nothing to do is no failure").toBe(0);
		expect(said.at(-1), "it says there was nothing to retire").toMatchObject({
			kind: "park",
			did: "kept",
		});
	});

	it("ends 1, retiring nothing, where this machine can't say which handover is its own", () => {
		const { at, said, marker } = left();

		const code = retireAnswered(
			["settle", HYPHA],
			{ retire: [SESSION] },
			(line) => said.push(line),
			{ ...at, names: { ...at.names, hostname: "unnamed", kept: undefined } },
		);

		expect(code, "its node hears that nothing was judged").toBe(1);
		expect(said.at(-1)?.kind, "and why, on a failed line").toBe("failed");
		expect(existsSync(marker), "the marker stands").toBe(true);
	});

	it("ends 1, retiring nothing, where the marker can't be read for the moment", () => {
		const one = left();
		const { at, said } = one;
		const busy = () => {
			throw Object.assign(new Error("EMFILE: too many open files"), {
				code: "EMFILE",
			});
		};

		const code = retireAnswered(
			["settle", HYPHA],
			{ retire: [SESSION] },
			(line) => said.push(line),
			{ ...at, from: { ...at.from, said: busy } },
		);

		heldUnretired(code, one, "a park unread is not a park that is none");
	});

	it.skipIf(process.getuid?.() === 0)(
		"ends 1, saying why, where it found the park and couldn't take its marker",
		() => {
			const { retires, said, marker, from } = left();
			chmodSync(join(from.park, "parked"), 0o555);

			const code = retires();

			expect(code, "its node reads that it didn't retire").toBe(1);
			expect(said.at(-1), "it says the park is kept").toMatchObject({
				kind: "park",
				did: "kept",
			});
			expect(
				(said.at(-1) as ParkLine).why,
				"and that it still reads as parked here",
			).toContain("still reads as parked on this machine");
			expect(existsSync(marker), "the marker stands").toBe(true);
		},
	);
});

describe("--retire asked wrongly", () => {
	it.each([
		["with --session beside it", { session: SESSION }],
		["with --tree beside it", { tree: "/some/tree" }],
		["with --landed beside it", { landed: true }],
		["twice", { retire: [SESSION, SESSION] }],
		["with a word that is no session's id", { retire: ["--help"] }],
		["with a moment that is no time", { "claimed-at": "lately" }],
		[
			"with a moment that names no zone, which would read as this machine's own",
			{ "claimed-at": "2026-12-18T14:20:00.123456789" },
		],
		["with a day for a moment", { "claimed-at": "2026-12-18" }],
	])("ends 64 %s and retires nothing", (_what, words) => {
		const { retires, said, marker } = left();

		const code = retires(words);

		expect(code, "asked wrongly").toBe(64);
		expect(said.length, "one line").toBe(1);
		expect(said[0], "a failure's, saying how to ask").toMatchObject({
			kind: "failed",
		});
		expect(existsSync(marker), "the park stands").toBe(true);
	});

	it("ends 64 on any form but a settle", () => {
		const { at, marker } = left();
		const said: Said[] = [];

		const code = retireAnswered(
			["arrive", HYPHA],
			{ retire: [SESSION] },
			(line) => said.push(line),
			at,
		);

		expect(code, "asked wrongly").toBe(64);
		expect(said[0], "saying only a settle takes it").toMatchObject({
			kind: "failed",
			why: "Only a settle takes --retire: pi-carry settle <hypha> --retire <id> [--claimed-at <moment>].",
		});
		expect(existsSync(marker), "the park stands").toBe(true);
	});

	it("ends 64 on --claimed-at with no --retire, which no other form takes", () => {
		const { at, marker } = left();
		const said: Said[] = [];

		const code = retireAnswered(
			["settle", HYPHA],
			{ "claimed-at": CLAIMED },
			(line) => said.push(line),
			at,
		);

		expect(code, "asked wrongly").toBe(64);
		expect(said[0], "saying only a retiring takes it").toMatchObject({
			kind: "failed",
		});
		expect(existsSync(marker), "the park stands").toBe(true);
	});

	it("answers nothing where --retire wasn't said, leaving the form to its own reader", () => {
		const { at } = left();

		const code = retireAnswered(["settle", HYPHA], {}, () => undefined, at);

		expect(code, "no code of its own").toBeUndefined();
	});
});
