/**
 * The park a session packed where it lay parked leaves on the
 * machine it left, retired by `pi-carry settle HYPHA --retire ID`
 * (lib/internal/carry/park-retired.ts): the marker the pack read
 * and what lay beside it go, a park made since stays, the word is
 * safe run twice, and it says one line and ends 0 unless it found
 * the park and could do nothing with it.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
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

type Said = ParkLine | { kind: "failed"; why: string };

/**
 * The machine a session packed parked at {@link PACKED} left: its
 * done file saying so, its marker made at `parkedAt` (none where
 * undefined), and its cache carry, pending warms and timed wake's
 * note beside it.
 */
function left(parkedAt: string | undefined = PACKED) {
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
		JSON.stringify({
			session: SESSION,
			quest: HYPHA,
			cwd: "~",
			trees: [],
			landsParked: true,
			parked: { addresses: ["RETIRE"], parkedAt: PACKED },
		}),
	);
	if (parkedAt !== undefined) {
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

	it("retires nothing where the done file doesn't say the session was packed parked", () => {
		const { retires, said, marker, done } = left();
		writeFileSync(
			done,
			JSON.stringify({ session: SESSION, quest: HYPHA, cwd: "~", trees: [] }),
		);

		const code = retires();

		expect(code, "nothing to do is no failure").toBe(0);
		expect(said.at(-1), "it says it kept the park").toMatchObject({
			kind: "park",
			did: "kept",
		});
		expect(
			existsSync(marker),
			"a session that carried itself keeps its marker",
		).toBe(true);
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
			why: "Only a settle takes --retire: pi-carry settle <hypha> --retire <id>.",
		});
		expect(existsSync(marker), "the park stands").toBe(true);
	});

	it("answers nothing where --retire wasn't said, leaving the form to its own reader", () => {
		const { at } = left();

		const code = retireAnswered(["settle", HYPHA], {}, () => undefined, at);

		expect(code, "no code of its own").toBeUndefined();
	});
});
