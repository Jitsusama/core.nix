/**
 * A park's marker names the boot it was made in by the machine's token
 * for it, which no clock moves: a marker of this boot's token stands
 * however the boot's time reads, and one of another token is no park.
 */

import { execFileSync } from "node:child_process";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	askWake,
	clearOutlivedParks,
	clearParkedNaming,
	isParked,
	parkedWithQuest,
	readParked,
} from "../../../../lib/internal/session/park.ts";
import {
	bootNamedIn,
	MARKER_BYTES,
	MARKERS_REMEMBERED,
	madeIn,
	markerRead,
	markerStandingAt,
	markParked,
	namedBootReader,
	type Parked,
	parkedPath,
	type ThisBoot,
	writeParked,
} from "../../../../lib/internal/session/park-marker.ts";

/**
 * Two boots' tokens, neither any machine's own: a case that passed its
 * boot along to nothing would be judged by the machine's, and fail.
 */
const THIS_BOOT = "0f1e2d3c-4b5a-4697-8887-766554433221";
const EARLIER_BOOT = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";

/** When the marker's file says it was written. */
const WRITTEN = new Date("2026-12-16T09:00:00.000Z");

/** A boot whose token can't be read now. */
const UNREAD = null;

/**
 * A boot read as begun an hour after the marker was written, as a clock
 * stepped forward by more than the boot's age reads it.
 */
const stepped = (token: string | null = THIS_BOOT): ThisBoot => ({
	token: () => token ?? undefined,
	booted: () => WRITTEN.getTime() + 3_600_000,
});

/** A boot read as begun an hour before the marker was written. */
const steady = (token: string | null = THIS_BOOT): ThisBoot => ({
	token: () => token ?? undefined,
	booted: () => WRITTEN.getTime() - 3_600_000,
});

let folder: string;

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "park-marker-"));
});

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

const marker = (session: string, boot?: string): Parked => ({
	session,
	sessionFile: `/logs/${session}.jsonl`,
	cwd: "/src",
	addresses: ["5L7BXF"],
	quest: "QEST-1",
	parkedAt: WRITTEN.toISOString(),
	pid: 7532,
	wake: join(folder, `${session}.wake`),
	...(boot === undefined ? {} : { boot }),
});

/** A marker on disk naming `boot`, or none, its file dated {@link WRITTEN}. */
const parked = (session: string, boot?: string): string => {
	writeParked(marker(session, boot), folder);
	const path = parkedPath(session, folder);
	utimesSync(path, WRITTEN, WRITTEN);
	return path;
};

describe("a marker naming this boot's token", () => {
	it("stands though the boot's time reads later than its file's, as after a clock stepped forward", () => {
		const path = parked("s-live", THIS_BOOT);

		expect(madeIn(path, stepped())).toBe("this");
		expect(isParked("s-live", folder, stepped()), "still parked").toBe(true);
		expect(readParked("s-live", folder, stepped())).toEqual(
			marker("s-live", THIS_BOOT),
		);
		expect(
			parkedWithQuest("QEST-1", folder, stepped()).map((one) => one.session),
		).toEqual(["s-live"]);
	});

	it("is not cleared by a start that reads the boot as later than it", () => {
		const path = parked("s-live", THIS_BOOT);

		expect(clearOutlivedParks(folder, stepped())).toEqual([]);
		expect(existsSync(path), `${path} stands`).toBe(true);
	});

	it("is still woken through its wake file", () => {
		parked("s-live", THIS_BOOT);

		expect(
			askWake("s-live", "2-80ECO2-1-aaaa", folder, new Date(), stepped()),
			"its wake asked",
		).toBe(true);
		expect(existsSync(join(folder, "s-live.wake")), "its wake written").toBe(
			true,
		);
	});

	it("is cleared by the holder whose wake it names", () => {
		const path = parked("s-live", THIS_BOOT);
		const wake = join(folder, "s-live.wake");

		expect(
			clearParkedNaming("s-live", wake, folder, stepped()),
		).toBeUndefined();
		expect(existsSync(path), `${path} is gone`).toBe(false);
	});
});

describe("a marker naming another boot's token", () => {
	it("is no park though its file's time is after the boot began", () => {
		const path = parked("s-old", EARLIER_BOOT);

		expect(madeIn(path, steady())).toBe("another");
		expect(isParked("s-old", folder, steady()), "parked no more").toBe(false);
		expect(readParked("s-old", folder, steady())).toBeUndefined();
		expect(parkedWithQuest("QEST-1", folder, steady())).toEqual([]);
		expect(
			askWake("s-old", "2-80ECO2-1-aaaa", folder, new Date(), steady()),
			"a wake no holder watches is never asked",
		).toBe(false);
		expect(existsSync(join(folder, "s-old.wake")), "a wake written").toBe(
			false,
		);
	});

	it("goes at the next start, and only it", () => {
		const old = parked("s-old", EARLIER_BOOT);
		const live = parked("s-live", THIS_BOOT);

		expect(clearOutlivedParks(folder, steady())).toEqual(["s-old"]);
		expect(existsSync(old), `${old}, of another boot, goes`).toBe(false);
		expect(existsSync(live), `${live}, of this boot, stays`).toBe(true);
	});

	it("goes with its token said, and one that went by its time with none", () => {
		parked("s-old", EARLIER_BOOT);
		parked("s-plain");
		parked("s-live", THIS_BOOT);
		const went: [string, string | undefined][] = [];

		clearOutlivedParks(folder, stepped(), (session, boot) =>
			went.push([session, boot]),
		);

		expect(went).toEqual([
			["s-old", EARLIER_BOOT],
			["s-plain", undefined],
		]);
	});

	it("is left alone by a holder that would clear its own, as no park of this boot", () => {
		const path = parked("s-old", EARLIER_BOOT);
		const wake = join(folder, "s-old.wake");

		expect(clearParkedNaming("s-old", wake, folder, steady())).toBeUndefined();
		expect(existsSync(path), `${path} is left for the start's sweep`).toBe(
			true,
		);
	});
});

describe("a marker naming a token where this boot's can't be read", () => {
	it("is made in a boot untold, whatever the boot's time", () => {
		const path = parked("s-live", THIS_BOOT);

		expect(madeIn(path, stepped(UNREAD))).toBe("untold");
		expect(madeIn(path, steady(UNREAD))).toBe("untold");
	});

	it("stands as a park, and no start clears it, since nothing judges it", () => {
		const path = parked("s-live", THIS_BOOT);

		expect(
			isParked("s-live", folder, stepped(UNREAD)),
			"a park, its boot untold",
		).toBe(true);
		expect(readParked("s-live", folder, stepped(UNREAD))?.session).toBe(
			"s-live",
		);
		expect(clearOutlivedParks(folder, stepped(UNREAD))).toEqual([]);
		expect(existsSync(path), `${path} stands`).toBe(true);
	});
});

describe("a marker naming no token, as one made before markers named one", () => {
	it("is judged by its file's time against the boot's, as it was", () => {
		const path = parked("s-plain");

		expect(madeIn(path, steady())).toBe("this");
		expect(
			isParked("s-plain", folder, steady()),
			"a park, written since the boot began",
		).toBe(true);
		expect(madeIn(path, stepped())).toBe("another");
		expect(
			isParked("s-plain", folder, stepped()),
			"a park, written before the boot began",
		).toBe(false);
		expect(clearOutlivedParks(folder, stepped())).toEqual(["s-plain"]);
	});

	it("is made in a boot untold where the machine won't say when it booted", () => {
		const path = parked("s-plain");
		const untimed: ThisBoot = {
			token: () => THIS_BOOT,
			booted: () => undefined,
		};

		expect(madeIn(path, untimed)).toBe("untold");
		expect(
			isParked("s-plain", folder, untimed),
			"a park, the boot's time untold",
		).toBe(true);
	});

	it.each<[string, unknown]>([
		["an empty token", ""],
		["a token that is a number", 7],
		["a token that is nothing", null],
	])("is one that says %s, which names no boot", (_what, boot) => {
		const path = parkedPath("s-odd", folder);
		mkdirSync(join(folder, "parked"), { recursive: true });
		writeFileSync(path, `${JSON.stringify({ ...marker("s-odd"), boot })}\n`);
		utimesSync(path, WRITTEN, WRITTEN);

		expect(madeIn(path, steady(EARLIER_BOOT))).toBe("this");
		expect(madeIn(path, stepped(THIS_BOOT))).toBe("another");
	});

	it("is one that can't be read as a marker at all", () => {
		const path = parkedPath("s-torn", folder);
		mkdirSync(join(folder, "parked"), { recursive: true });
		writeFileSync(path, '{"session":"s-torn","boot":"');
		utimesSync(path, WRITTEN, WRITTEN);

		expect(madeIn(path, steady())).toBe("this");
		expect(madeIn(path, stepped())).toBe("another");
	});

	it.each<[string, (path: string) => void]>([
		[
			"a pipe, which a read would wait on for good",
			(path) => {
				execFileSync("mkfifo", [path]);
				utimesSync(path, WRITTEN, WRITTEN);
			},
		],
		[
			"a link to a marker of this boot's token",
			(path) => symlinkSync(parked("s-linked", THIS_BOOT), path),
		],
		[
			"a file past a marker's length, though it names this boot's token",
			(path) => {
				const long = {
					...marker("s-not", THIS_BOOT),
					cwd: "x".repeat(MARKER_BYTES),
				};
				writeFileSync(path, JSON.stringify(long));
				utimesSync(path, WRITTEN, WRITTEN);
			},
		],
	])(
		"is %s at a marker's name, read for no token and held by none",
		(_what, put) => {
			const path = parkedPath("s-not", folder);
			mkdirSync(join(folder, "parked"), { recursive: true });
			put(path);

			expect(madeIn(path, steady())).toBe("this");
			expect(madeIn(path, stepped())).toBe("another");
			expect(markerRead(path, steady()), "and is no marker").toBeUndefined();
			expect(readParked("s-not", folder, steady())).toBeUndefined();
		},
	);
});

describe("a marker that isn't there", () => {
	it("was made in no boot, and is no park", () => {
		expect(madeIn(parkedPath("s-none", folder), steady())).toBeUndefined();
		expect(isParked("s-none", folder, steady()), "a park, with no marker").toBe(
			false,
		);
		expect(markerRead(parkedPath("s-none", folder), steady())).toBeUndefined();
	});

	it("is none either where what should be its folder is a file", () => {
		mkdirSync(join(folder, "parked"), { recursive: true });
		writeFileSync(join(folder, "parked", "s-in"), "a file, not a folder");
		const under = join(folder, "parked", "s-in", "under.json");

		expect(madeIn(under, steady())).toBeUndefined();
	});

	it("fails the ask where it can't be looked at, rather than reading as no park", () => {
		const unlookable = `${parkedPath("s-long", folder)}${"x".repeat(5000)}`;

		expect(() => madeIn(unlookable, steady())).toThrow(/ENAMETOOLONG/);
		expect(
			isParked(`s-long${"x".repeat(5000)}`, folder, steady()),
			"a park, by a name too long to look at",
		).toBe(false);
	});
});

describe("a marker read whole", () => {
	it("says the boot it was made in beside what it says, from one look", () => {
		const path = parked("s-live", THIS_BOOT);

		expect(markerRead(path, stepped())).toEqual({
			marker: marker("s-live", THIS_BOOT),
			made: "this",
		});
		expect(markerRead(path, stepped(EARLIER_BOOT))?.made).toBe("another");
		expect(markerRead(path, stepped(UNREAD))?.made).toBe("untold");
	});

	it("is judged by time where it names no token", () => {
		const path = parked("s-plain");

		expect(markerRead(path, steady())?.made).toBe("this");
		expect(markerRead(path, stepped())?.made).toBe("another");
	});

	it("is not read as a session not parked where a fault of the moment stopped the read", () => {
		const path = parked("s-live", THIS_BOOT);
		const failing = (code: string) => () => {
			throw Object.assign(new Error(code), { code });
		};

		expect(() => markerRead(path, stepped(), failing("EMFILE"))).toThrow(
			"EMFILE",
		);
		expect(() => markerStandingAt(path, stepped(), failing("ENOMEM"))).toThrow(
			"ENOMEM",
		);
		expect(
			markerRead(path, stepped(), failing("ENOENT")),
			"gone is not parked",
		).toBeUndefined();
		expect(
			markerStandingAt(path, stepped(), failing("ELOOP")),
			"a link is no park",
		).toBeUndefined();
		expect(markerStandingAt(path, stepped())).toEqual(
			marker("s-live", THIS_BOOT),
		);
	});
});

describe("writing a marker", () => {
	it("names this boot's token when a park is marked", () => {
		markParked(marker("s-new"), folder, () => THIS_BOOT);

		const written: unknown = JSON.parse(
			readFileSync(parkedPath("s-new", folder), "utf8"),
		);
		expect(written).toEqual(marker("s-new", THIS_BOOT));
	});

	it("names none while this boot's token can't be read, so its time judges it", () => {
		markParked(marker("s-new"), folder, () => undefined);

		const written: unknown = JSON.parse(
			readFileSync(parkedPath("s-new", folder), "utf8"),
		);
		expect(written).toEqual(marker("s-new"));
	});

	it("keeps the boot a marker already names", () => {
		markParked(marker("s-new", EARLIER_BOOT), folder, () => THIS_BOOT);

		expect(madeIn(parkedPath("s-new", folder), steady())).toBe("another");
	});
});

describe("the token a marker names, remembered", () => {
	const reading = () => {
		const read = vi.fn((path: string) =>
			existsSync(path)
				? (JSON.parse(readFileSync(path, "utf8")) as { boot?: string }).boot
				: undefined,
		);
		return { read, names: namedBootReader(read) };
	};

	it("costs one read of a marker however often it is asked of, whether it names a boot or none", () => {
		const path = parked("s-live", THIS_BOOT);
		const plain = parked("s-plain");
		const { read, names } = reading();

		// Asked of in turn, as a host asks of each parked peer of a message.
		for (let asked = 0; asked < 5; asked++) {
			expect(madeIn(path, stepped(), names)).toBe("this");
			expect(madeIn(plain, steady(), names)).toBe("this");
		}

		expect(read).toHaveBeenCalledTimes(2);
	});

	it("is not read as naming none where a fault of the moment stopped the read", () => {
		const path = parked("s-live", THIS_BOOT);
		const failing = (code: string) => () => {
			throw Object.assign(new Error(code), { code });
		};

		expect(bootNamedIn(path)).toBe(THIS_BOOT);
		expect(() => bootNamedIn(path, failing("EMFILE"))).toThrow("EMFILE");
		expect(bootNamedIn(path, failing("ENOENT")), "gone names none").toBe(
			undefined,
		);
		expect(bootNamedIn(path, failing("ELOOP")), "a link names none").toBe(
			undefined,
		);
	});

	it("keeps nothing of a read a passing fault stopped, and reads again at the next ask", () => {
		const path = parked("s-live", THIS_BOOT);
		const { read, names } = reading();
		read.mockImplementationOnce(() => {
			throw Object.assign(new Error("too many open files"), { code: "EMFILE" });
		});

		expect(madeIn(path, stepped(), names), "judged by nothing").toBe("untold");
		expect(madeIn(path, stepped(), names), "read again").toBe("this");
		expect(madeIn(path, stepped(), names)).toBe("this");
		expect(read).toHaveBeenCalledTimes(2);
	});

	it("is read again once the marker is written anew", () => {
		const path = parked("s-back", EARLIER_BOOT);
		const { read, names } = reading();
		expect(madeIn(path, steady(), names)).toBe("another");

		// Woken and parked again in this boot: its marker is replaced whole.
		writeParked(marker("s-back", THIS_BOOT), folder);

		expect(madeIn(path, steady(), names)).toBe("this");
		expect(read).toHaveBeenCalledTimes(2);
	});

	it("is read again once a marker that went is back", () => {
		const path = parked("s-back", EARLIER_BOOT);
		const { read, names } = reading();
		expect(madeIn(path, steady(), names)).toBe("another");
		rmSync(path);
		expect(madeIn(path, steady(), names)).toBeUndefined();

		// Parked again in this boot, its file's time the present.
		writeParked(marker("s-back", THIS_BOOT), folder);

		expect(madeIn(path, steady(), names)).toBe("this");
		expect(read).toHaveBeenCalledTimes(2);
	});

	it("keeps no more markers than its bound, reading again past it", () => {
		const first = parked("s-0", THIS_BOOT);
		const { read, names } = reading();
		const at = { ino: 1, mtimeMs: 1, ctimeMs: 1, size: 1 };
		expect(madeIn(first, steady(), names)).toBe("this");

		// As many more markers as it keeps, each asked of once.
		for (let n = 1; n <= MARKERS_REMEMBERED; n++) {
			names(first.replace("s-0", `s-${n}`), at);
		}
		read.mockClear();
		expect(madeIn(first, steady(), names)).toBe("this");

		expect(read, "the first was dropped, and read again").toHaveBeenCalledTimes(
			1,
		);
	});
});
