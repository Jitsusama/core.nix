/**
 * Retiring a packed session's park while its holder parks it again:
 * the races the retire's second look guards against, driven through
 * node:fs. A park written between the two looks is put back whole,
 * with its cache carry, pending warms and timed wake's note, never
 * over a newer one, and by a copy where the folder takes no link.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	type Packed,
	type ParkLine,
	parkRetired,
} from "../../../../lib/internal/carry/park-retired.ts";
import {
	markParked,
	type Parked,
	parkedPath,
} from "../../../../lib/internal/session/park-marker.ts";
import { folder, removeAll } from "./support/machines.ts";

/**
 * What runs in place of renameSync or linkSync while a test sets it,
 * to write another park's marker at the moment a race would.
 */
const fsRaces = vi.hoisted(() => ({
	rename: undefined as (() => void) | undefined,
	link: undefined as (() => void) | undefined,
}));

vi.mock("node:fs", async (importOriginal) => {
	const real = await importOriginal<typeof import("node:fs")>();
	const renameSync = ((...args: Parameters<typeof real.renameSync>) => {
		const race = fsRaces.rename;
		if (race && String(args[1]).endsWith(".clearing")) {
			fsRaces.rename = undefined;
			race();
		}
		return real.renameSync(...args);
	}) as typeof real.renameSync;
	const linkSync = ((...args: Parameters<typeof real.linkSync>) => {
		const race = fsRaces.link;
		if (race) {
			fsRaces.link = undefined;
			race();
		}
		return real.linkSync(...args);
	}) as typeof real.linkSync;
	const mocked = { ...real, renameSync, linkSync };
	return { ...mocked, default: mocked };
});

const made: string[] = [];
afterEach(() => {
	fsRaces.rename = undefined;
	fsRaces.link = undefined;
	removeAll(made);
});

const HYPHA = "QEST-20261218-RETIRE";
const SESSION = "01a19111-retired";
const PACKED = "2026-12-18T14:00:00.000Z";
const SINCE = "2026-12-18T15:00:00.000Z";
const NEWER = "2026-12-18T16:00:00.000Z";
/** When its node laid the claim on the park made at {@link PACKED}. */
const CLAIMED = "2026-12-18T14:20:00.123456789Z";

/**
 * The machine a session packed parked at {@link PACKED} left, its
 * marker standing with what a park keeps beside it, and how a park
 * made at another moment is written over it.
 */
function left() {
	const root = folder(made, "left");
	const from = {
		park: join(root, "park"),
		warming: join(root, "warming"),
		pending: join(root, "pending"),
		flow: join(root, "flow"),
	};
	const parks = (parkedAt: string): Parked => ({
		session: SESSION,
		sessionFile: join(root, "its.jsonl"),
		cwd: root,
		addresses: ["RETIRE"],
		parkedAt,
		pid: 2,
		wake: "",
	});
	markParked(parks(PACKED), from.park);
	const beside = [
		join(from.warming, `${SESSION}.json.gz`),
		join(from.pending, `${SESSION}.jsonl`),
		join(from.flow, "wakes", `${SESSION}.json`),
	];
	for (const file of beside) {
		mkdirSync(dirname(file), { recursive: true });
		writeFileSync(file, "kept while it slept\n");
	}
	const marker = parkedPath(SESSION, from.park);
	const retiring = (packed: Packed) => () =>
		parkRetired({
			hypha: HYPHA,
			session: SESSION,
			packed,
			from,
			self: 4242,
			now: Date.parse("2026-12-18T17:00:00.000Z"),
		});
	const retires = retiring({ at: PACKED });
	const retiresClaimed = retiring({ claimed: CLAIMED });
	const parksAgain = (parkedAt: string) => () =>
		markParked(parks(parkedAt), from.park);
	const standing = () =>
		(JSON.parse(readFileSync(marker, "utf8")) as Parked).parkedAt;
	const aside = () =>
		readdirSync(dirname(marker)).filter((name) => name.endsWith(".clearing"));
	return {
		from,
		marker,
		beside,
		retires,
		retiring,
		retiresClaimed,
		parksAgain,
		standing,
		aside,
	};
}

/** A link refused as a folder that takes none refuses it. */
const noLinks = () => {
	throw Object.assign(new Error("EPERM: operation not permitted, link"), {
		code: "EPERM",
	});
};

describe("a retire that fails with the marker in hand", () => {
	it("puts the marker back, so what it says is true and the next ask retires it", () => {
		const { retires, standing, beside, aside, from } = left();
		// A folder where the cache carry lay: taking it away is refused.
		const [carry] = beside;
		rmSync(carry ?? "");
		mkdirSync(join(carry ?? "", "in the way"), { recursive: true });

		const failed = retires();

		expect(failed.well, "its node hears it didn't retire").toBe(false);
		expect(failed.line.why, "and that the park still stands").toContain(
			"still reads as parked on this machine",
		);
		expect(standing(), "which it does: the marker is back").toBe(PACKED);
		expect(aside(), "with nothing left set aside").toEqual([]);
		rmSync(carry ?? "", { recursive: true });
		mkdirSync(from.warming, { recursive: true });

		const again = retires();

		expect(again.line, "asked again, it is retired").toEqual({
			kind: "park",
			session: SESSION,
			did: "retired",
		});
	});

	it("says its holder took the park, where the marker went between its two looks", () => {
		const { retires, marker, beside } = left();
		fsRaces.rename = () => rmSync(marker);

		const retired = retires();

		expect(retired.well, "nothing is left to do").toBe(true);
		expect(retired.line.why, "and no park is said to be made again").toContain(
			"its holder took the park",
		);
		expect(
			beside.filter((file) => !existsSync(file)),
			"what lay beside it is that holder's",
		).toEqual([]);
	});
});

describe("a retire handed a claim that reads as no time", () => {
	it("ends 1 and keeps the marker, never reading it as a later park", () => {
		const { retiring, standing, beside } = left();

		const retired = retiring({ claimed: "lately" })();

		expect(retired.well, "its node hears a park stands unjudged").toBe(false);
		expect(standing(), "the marker stands").toBe(PACKED);
		expect(
			beside.filter((file) => !existsSync(file)),
			"with all that lies beside it",
		).toEqual([]);
	});
});

describe("a park made between the retire's two looks", () => {
	it("is put back and kept, with its cache carry, its pending warms and its timed wake's note", () => {
		const { retires, parksAgain, standing, beside, aside } = left();
		fsRaces.rename = parksAgain(SINCE);

		const retired = retires();

		expect(retired.well, "keeping it is no failure").toBe(true);
		expect(retired.line, "it says the park is kept").toMatchObject({
			kind: "park",
			did: "kept",
		} satisfies Partial<ParkLine>);
		expect(standing(), "the park made since stands again").toBe(SINCE);
		expect(
			beside.filter((file) => !existsSync(file)),
			"and what lies beside it is its own still",
		).toEqual([]);
		expect(aside(), "nothing is left set aside").toEqual([]);
	});

	it("is put back and kept where the retire goes by its node's claim, being made after it", () => {
		const { retiresClaimed, parksAgain, standing, beside, aside } = left();
		fsRaces.rename = parksAgain(SINCE);

		const retired = retiresClaimed();

		expect(retired.well, "keeping it is no failure").toBe(true);
		expect(retired.line, "it says the park is kept").toMatchObject({
			kind: "park",
			did: "kept",
		} satisfies Partial<ParkLine>);
		expect(standing(), "the park made since stands again").toBe(SINCE);
		expect(
			beside.filter((file) => !existsSync(file)),
			"and what lies beside it is its own still",
		).toEqual([]);
		expect(aside(), "nothing is left set aside").toEqual([]);
	});

	it("is put back and kept, the word ending 1, where its moment reads as no time under a claim", () => {
		const { retiresClaimed, parksAgain, standing, beside, aside } = left();
		fsRaces.rename = parksAgain("lately");

		const retired = retiresClaimed();

		expect(retired.well, "its node hears a park stands unjudged").toBe(false);
		expect(standing(), "the park made since stands again").toBe("lately");
		expect(
			beside.filter((file) => !existsSync(file)),
			"and nothing that lies beside it was taken",
		).toEqual([]);
		expect(aside(), "nothing is left set aside").toEqual([]);
	});

	it("is never put back over a newer one standing by then", () => {
		const { retires, parksAgain, standing, aside } = left();
		fsRaces.rename = parksAgain(SINCE);
		fsRaces.link = parksAgain(NEWER);

		const retired = retires();

		expect(retired.well, "keeping it is no failure").toBe(true);
		expect(standing(), "the newest park is the one that stands").toBe(NEWER);
		expect(aside(), "and nothing is left set aside").toEqual([]);
	});

	it("is put back by a copy where the folder takes no link", () => {
		const { retires, parksAgain, standing, beside, aside } = left();
		fsRaces.rename = parksAgain(SINCE);
		fsRaces.link = noLinks;

		const retired = retires();

		expect(retired.well, "keeping it is no failure").toBe(true);
		expect(standing(), "the park made since stands again").toBe(SINCE);
		expect(
			beside.filter((file) => !existsSync(file)),
			"with what lies beside it",
		).toEqual([]);
		expect(aside(), "and nothing is left set aside").toEqual([]);
	});
});
