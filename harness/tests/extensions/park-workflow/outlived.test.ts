/**
 * What a session's start says of the park markers a boot ended: each
 * by its session, kept in a file beside the markers and said where the
 * starting session's words are read, since a marker's going is not
 * undone and nothing else says a session was parked.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	utimesSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	clearedLog,
	clearedSaid,
	sweepOutlived,
} from "../../../extensions/park-workflow/outlived.ts";
import {
	type Parkable,
	watch,
} from "../../../extensions/park-workflow/watch.ts";
import {
	type Parked,
	parkedPath,
	parkSwitch,
	writeParked,
} from "../../../lib/internal/session/park.ts";
import { installTestHost } from "../../support/session-host.ts";

/** When the Mac read on 16 December 2026 booted, by its own kernel. */
const BOOTED = Date.parse("2026-12-05T03:49:19Z");
const booted = (): number => BOOTED;

/** A token as a Mac's boot goes by, and an earlier boot's; no machine's own. */
const TOKEN = "1B2C3D4E-5F60-4A1B-8C2D-3E4F5A6B7C8D";
const EARLIER = "0B5A7C7E-3C1D-4A52-9E0B-6F2E1D9C8A77";
const token = (): string => TOKEN;

/** That boot, as a clearing's line is told of it. */
const BOOT = { token: TOKEN, at: BOOTED };

/** The session of 17 November whose marker named no boot, as a clearing took it. */
const NOV_17 = [{ session: "s-nov-17" }];

let folder: string;
let written: string[];

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "park-outlived-"));
	written = [];
	vi.spyOn(process.stderr, "write").mockImplementation((chunk) => {
		written.push(String(chunk));
		return true;
	});
});

afterEach(() => {
	vi.restoreAllMocks();
	rmSync(folder, { recursive: true, force: true });
});

/** Parks `session`, its marker written at `when`, naming `boot` where given. */
function parkedAt(session: string, when: number, boot?: string): void {
	const marker: Parked = {
		session,
		sessionFile: `/logs/${session}.jsonl`,
		cwd: "/src",
		addresses: ["5L7BXF"],
		parkedAt: new Date(when).toISOString(),
		pid: 7532,
		wake: join(folder, `${session}.wake`),
		...(boot === undefined ? {} : { boot }),
	};
	writeParked(marker, folder);
	utimesSync(parkedPath(session, folder), new Date(when), new Date(when));
}

/** Which of `sessions` still have a marker. */
function standing(...sessions: string[]): string[] {
	return sessions.filter((session) => existsSync(parkedPath(session, folder)));
}

/** The lines the folder's file keeps, each without the time it was kept. */
function keptLines(): string[] {
	if (!existsSync(clearedLog(folder))) return [];
	return readFileSync(clearedLog(folder), "utf8")
		.split("\n")
		.filter(Boolean)
		.map((line) => line.replace(/^\d{4}-\d\d-\d\dT[\d:.]+Z /, ""));
}

const TWO_WENT =
	"park: cleared 2 park markers made before this boot (1B2C3D4E-5F60-4A1B-8C2D-3E4F5A6B7C8D, begun 2026-12-05T03:49:19.000Z). Their sessions are parked no more; each resumes from its log, and its park keeps no tree from the sweep. They are: s-nov-17, s-second-before";

describe("clearing what a boot outlived", () => {
	it("takes each marker of another boot's token, whenever written, and none of this boot's", () => {
		parkedAt("s-live-before", BOOTED - 3_600_000, TOKEN);
		parkedAt("s-live-since", BOOTED + 60_000, TOKEN);
		parkedAt("s-dead-before", BOOTED - 3_600_000, EARLIER);
		parkedAt("s-dead-since", BOOTED + 60_000, EARLIER);

		sweepOutlived(folder, { booted, token });

		expect({
			stand: standing(
				"s-live-before",
				"s-live-since",
				"s-dead-before",
				"s-dead-since",
			),
			kept: keptLines(),
		}).toEqual({
			stand: ["s-live-before", "s-live-since"],
			kept: [
				"park: cleared 2 park markers made before this boot (1B2C3D4E-5F60-4A1B-8C2D-3E4F5A6B7C8D, begun 2026-12-05T03:49:19.000Z). Their sessions are parked no more; each resumes from its log, and its park keeps no tree from the sweep. They are: s-dead-before (named boot 0B5A7C7E-3C1D-4A52-9E0B-6F2E1D9C8A77), s-dead-since (named boot 0B5A7C7E-3C1D-4A52-9E0B-6F2E1D9C8A77)",
			],
		});
	});

	it("says which went for another boot's token and which by its file's time", () => {
		parkedAt("s-dead-since", BOOTED + 60_000, EARLIER);
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));

		sweepOutlived(folder, { booted, token });

		expect(keptLines().map((line) => line.split("They are: ")[1])).toEqual([
			"s-dead-since (named boot 0B5A7C7E-3C1D-4A52-9E0B-6F2E1D9C8A77), s-nov-17",
		]);
	});

	it("takes none that names a token while this boot's can't be read", () => {
		parkedAt("s-dead-before", BOOTED - 3_600_000, EARLIER);

		sweepOutlived(folder, { booted, token: () => undefined });

		expect({ stand: standing("s-dead-before"), kept: keptLines() }).toEqual({
			stand: ["s-dead-before"],
			kept: [],
		});
	});

	it("takes each marker naming no token that was written before the boot, to the second, and keeps and logs a line naming the boot and each session", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));
		parkedAt("s-second-before", BOOTED - 1000);
		parkedAt("s-at-the-boot", BOOTED);
		parkedAt("s-since", BOOTED + 60_000);

		sweepOutlived(folder, { booted, token });

		expect({
			stand: standing(
				"s-nov-17",
				"s-second-before",
				"s-at-the-boot",
				"s-since",
			),
			kept: keptLines(),
			logged: written,
		}).toEqual({
			stand: ["s-at-the-boot", "s-since"],
			kept: [TWO_WENT],
			logged: [`${TWO_WENT}\n`],
		});
	});

	it("keeps and says nothing where no marker went", () => {
		parkedAt("s-since", BOOTED + 60_000);
		const screen: string[] = [];

		sweepOutlived(folder, {
			booted,
			token,
			screen: (line) => screen.push(line),
		});

		expect({ screen, kept: keptLines(), logged: written }).toEqual({
			screen: [],
			kept: [],
			logged: [],
		});
	});

	it("tells a screen where the sessions are named, and writes nothing under it", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));
		const screen: string[] = [];

		sweepOutlived(folder, {
			booted,
			token,
			screen: (line) => screen.push(line),
		});

		expect({ screen, kept: keptLines(), logged: written }).toEqual({
			screen: [
				`park: cleared 1 park marker made before this boot (1B2C3D4E-5F60-4A1B-8C2D-3E4F5A6B7C8D, begun 2026-12-05T03:49:19.000Z). Their sessions are parked no more; each resumes from its log, and its park keeps no tree from the sweep. They are named in ${clearedLog(folder)}.`,
			],
			kept: [clearedSaid(NOV_17, BOOT)],
			logged: [],
		});
	});

	it("tells a screen and the log both where a host holds the session", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));
		const screen: string[] = [];
		const host = installTestHost();

		try {
			sweepOutlived(folder, {
				booted,
				token,
				screen: (line) => screen.push(line),
			});
		} finally {
			host.dispose();
		}

		expect({ screens: screen.length, logged: written }).toEqual({
			screens: 1,
			logged: [`${clearedSaid(NOV_17, BOOT)}\n`],
		});
	});

	it("names each session to a screen where no file could keep them", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));
		// A folder where the file would be can't be appended to.
		mkdirSync(clearedLog(folder));
		const screen: string[] = [];

		sweepOutlived(folder, {
			booted,
			token,
			screen: (line) => screen.push(line),
		});

		expect(screen).toEqual([clearedSaid(NOV_17, BOOT)]);
	});

	it("logs it on standard error where the session has no screen", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));

		sweepOutlived(folder, { booted, token });

		expect(written).toEqual([`${clearedSaid(NOV_17, BOOT)}\n`]);
	});
});

describe("a session's start", () => {
	it("has the clearing say what went on its own screen, where it tells its person", () => {
		const told: string[] = [];
		const swept: (string | undefined)[] = [];
		const starting = {
			hasUI: true,
			cwd: "/src",
			isIdle: () => true,
			hasPendingMessages: () => false,
			shutdown: () => undefined,
			ui: { getEditorText: () => "" },
			sessionManager: {
				getSessionId: () => "s-starting",
				getSessionFile: () => join(folder, "s-starting.jsonl"),
			},
		} as unknown as Parkable;

		watch(starting, createEventBus(), {
			env: {},
			args: [],
			switchPath: parkSwitch(folder),
			folder,
			clock: false,
			tell: (line) => told.push(line),
			sweep: (from, asks) => {
				swept.push(from);
				asks?.screen?.("cleared one");
			},
		}).stop();

		expect({ swept, told }).toEqual({
			swept: [folder],
			told: ["cleared one"],
		});
	});
});

describe("the line a clearing says", () => {
	it("names no boot where none is said, and never a name's odd characters raw", () => {
		expect(
			clearedSaid([
				{ session: "s-1" },
				{ session: "s\n2\u001b[31m", boot: "b\u001b[31m" },
			]),
		).toBe(
			"park: cleared 2 park markers made before this boot. Their sessions are parked no more; each resumes from its log, and its park keeps no tree from the sweep. They are: s-1, s?2??31m (named boot b??31m)",
		);
	});

	it("names the boot by its token alone, or by its time alone, where only one reads", () => {
		const opening = (line: string) => line.split(". Their sessions")[0];

		expect([
			opening(clearedSaid([{ session: "s-1" }], { token: TOKEN })),
			opening(clearedSaid([{ session: "s-1" }], { at: BOOTED })),
		]).toEqual([
			"park: cleared 1 park marker made before this boot (1B2C3D4E-5F60-4A1B-8C2D-3E4F5A6B7C8D)",
			"park: cleared 1 park marker made before this boot (begun 2026-12-05T03:49:19.000Z)",
		]);
	});
});
