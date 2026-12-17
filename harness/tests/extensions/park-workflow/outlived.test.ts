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

/** Parks `session`, its marker written at `when`. */
function parkedAt(session: string, when: number): void {
	const marker: Parked = {
		session,
		sessionFile: `/logs/${session}.jsonl`,
		cwd: "/src",
		addresses: ["5L7BXF"],
		parkedAt: new Date(when).toISOString(),
		pid: 7532,
		wake: join(folder, `${session}.wake`),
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
	"park: cleared 2 park markers written before this boot began (2026-12-05T03:49:19.000Z). Their sessions are parked no more; each resumes from its log, and its park keeps no tree from the sweep. They are: s-nov-17, s-second-before";

describe("clearing what a boot outlived", () => {
	it("takes each marker written before the boot, to the second, and keeps and logs a line naming the boot and each session", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));
		parkedAt("s-second-before", BOOTED - 1000);
		parkedAt("s-at-the-boot", BOOTED);
		parkedAt("s-since", BOOTED + 60_000);

		sweepOutlived(folder, { booted });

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

		sweepOutlived(folder, { booted, screen: (line) => screen.push(line) });

		expect({ screen, kept: keptLines(), logged: written }).toEqual({
			screen: [],
			kept: [],
			logged: [],
		});
	});

	it("tells a screen where the sessions are named, and writes nothing under it", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));
		const screen: string[] = [];

		sweepOutlived(folder, { booted, screen: (line) => screen.push(line) });

		expect({ screen, kept: keptLines(), logged: written }).toEqual({
			screen: [
				`park: cleared 1 park marker written before this boot began (2026-12-05T03:49:19.000Z). Their sessions are parked no more; each resumes from its log, and its park keeps no tree from the sweep. They are named in ${clearedLog(folder)}.`,
			],
			kept: [clearedSaid(["s-nov-17"], BOOTED)],
			logged: [],
		});
	});

	it("tells a screen and the log both where a host holds the session", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));
		const screen: string[] = [];
		const host = installTestHost();

		try {
			sweepOutlived(folder, { booted, screen: (line) => screen.push(line) });
		} finally {
			host.dispose();
		}

		expect({ screens: screen.length, logged: written }).toEqual({
			screens: 1,
			logged: [`${clearedSaid(["s-nov-17"], BOOTED)}\n`],
		});
	});

	it("names each session to a screen where no file could keep them", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));
		// A folder where the file would be can't be appended to.
		mkdirSync(clearedLog(folder));
		const screen: string[] = [];

		sweepOutlived(folder, { booted, screen: (line) => screen.push(line) });

		expect(screen).toEqual([clearedSaid(["s-nov-17"], BOOTED)]);
	});

	it("logs it on standard error where the session has no screen", () => {
		parkedAt("s-nov-17", Date.parse("2026-11-17T05:50:43Z"));

		sweepOutlived(folder, { booted });

		expect(written).toEqual([`${clearedSaid(["s-nov-17"], BOOTED)}\n`]);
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
	it("names no time where the boot's is not said, and never a name's odd characters raw", () => {
		expect(clearedSaid(["s-1", "s\n2\u001b[31m"])).toBe(
			"park: cleared 2 park markers written before this boot began. Their sessions are parked no more; each resumes from its log, and its park keeps no tree from the sweep. They are: s-1, s?2??31m",
		);
	});
});
