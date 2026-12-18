/**
 * What the rest of a head's check leaves to test:host where a room's
 * gate runs the two beside each other (scripts/gate-lanes.sh). Until
 * 18 December 2026 the rest lane ran the host's whole suites among the
 * process files a change reaches, wherever the gate named a runtime,
 * while test:host ran them beside it: one gate's rest took 1,904 s so,
 * for 652 s of test:host. The gate now starts the host lane first and
 * tells the rest lane to leave test:host's files to it only once that
 * lane has said it starts test:host on a runtime. bash runs
 * lent-check-gate.sh and host-gate.sh as they stand, on a room as
 * gate-lanes.test.ts makes one.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
// Imported only to be named, so `--changed` runs this file when a script
// it runs changes alone; it runs them from their paths below, and the
// last as the check each case commits a stand-in for.
import "../../scripts/gate-lanes.sh";
import "../../scripts/host-gate.sh";
import "../../scripts/lent-check-gate.sh";
import "../../scripts/lent-check-run.sh";
import { scriptsAtTop } from "./support/gate-folder.ts";
import {
	onCores as judged,
	LANED_CHECK,
	lanedRoom,
} from "./support/lane-rooms.ts";
import { commit, kept, type Machine } from "./support/room-gates.ts";

const SCRIPTS = scriptsAtTop();
const LENT_GATE = join(SCRIPTS, "lent-check-gate.sh");
const HOST_GATE = join(SCRIPTS, "host-gate.sh");
/** A file a host runs, so a change that holds it owes test:host. */
const HOSTED = "host/engine/engine.ts";
/** The check of a head cut before a rest lane could be told to leave files. */
const OLDER_CHECK = LANED_CHECK.replaceAll("LENT_CHECK_HOSTED", "that word");

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

/** A cloud room for one case, which goes when the case ends. */
const machine = (): Promise<Machine> => lanedRoom(made);

/** What the lane `name` said it was told to leave to test:host, at `sha`. */
function told(on: Machine, sha: string, name: string): string | undefined {
	const line = kept(on, sha, "lent-check")
		.split("\n")
		.find((each) => each.startsWith(`lane ${name} at `));
	return / left to test:host (\S+)$/.exec(line ?? "")?.[1];
}

describe("lent-check-gate.sh, its lanes beside each other on a cloud room", () => {
	it("tells the rest lane to leave test:host's files where test:host starts beside it, and says how many it left", async () => {
		const on = await machine();
		const sha = await commit(on, [HOSTED], LANED_CHECK);

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(told(on, sha, "rest")).toBe("1");
		expect(told(on, sha, "unit"), "the unit lane holds none of them").toBe(
			"no",
		);
		expect(answered.said).toMatch(
			/^lent-check-gate: lane rest, 4 at once: ended 0 in \d+ s, load \S+, 7 files left to test:host: tests\/host\/whole\/\*\* tests\/host\/soak\/\*\*$/m,
		);
		expect(answered.said).toMatch(
			/^lent-check-gate: lane unit, 4 at once: ended 0 in \d+ s, load \S+$/m,
		);
	});

	it("tells it nothing where no test:host is owed, so the rest runs them as before", async () => {
		const on = await machine();
		const sha = await commit(on, ["lib/plain.ts"], LANED_CHECK);

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(told(on, sha, "rest")).toBe("no");
		expect(answered.said).toMatch(
			/^lent-check-gate: lane rest, 4 at once: ended 0 in \d+ s, load \S+$/m,
		);
	});

	it("tells nothing to a head whose own check doesn't name the word", async () => {
		const on = await machine();
		const sha = await commit(on, [HOSTED], OLDER_CHECK);

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(told(on, sha, "rest")).toBe("no");
		expect(answered.said).not.toContain("left to test:host");
	});

	it("tells nothing where the gate's own shell names the word", async () => {
		const on = await machine();
		const sha = await commit(on, ["lib/plain.ts"], LANED_CHECK);

		const answered = await judged(on, LENT_GATE, sha, 16, {
			LENT_CHECK_HOSTED: "1",
		});

		expect(answered.code, answered.said).toBe(0);
		expect(told(on, sha, "rest")).toBe("no");
		expect(told(on, sha, "unit")).toBe("no");
	});

	it("says the count is unread where the rest lane says none", async () => {
		const on = await machine();
		const sha = await commit(on, [HOSTED, "lib/counts-none.ts"], LANED_CHECK);

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toMatch(
			/^lent-check-gate: lane rest, 4 at once: ended 0 in \d+ s, load \S+, an unread count of files left to test:host$/m,
		);
	});

	it("refuses where test:host fails, whatever the rest lane left to it", async () => {
		const on = await machine();
		const sha = await commit(on, [HOSTED, "host/broken.ts"], LANED_CHECK);

		const answered = await judged(on, LENT_GATE, sha);

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain("ended 1, so it doesn't merge.");
	});
});

describe("host-gate.sh, started as the lane that runs test:host", () => {
	/** Where a lane is told to say what it did, and where it says it starts. */
	const says = (): string => join(folder(made, "lane"), "host.said");
	const starts = (said: string): string => said.replace(/\.said$/, ".starts");

	it("says first that test:host starts, and on which runtime", async () => {
		const on = await machine();
		const sha = await commit(on, [HOSTED], LANED_CHECK);
		const said = says();

		const answered = await judged(on, HOST_GATE, sha, 16, {
			HARNESS_GATE_LANE: said,
		});

		expect(answered.code, answered.said).toBe(0);
		expect(readFileSync(starts(said), "utf8")).toBe(`starts ${on.runtime}\n`);
	});

	it.each([
		["none is owed", "docs/notes.md", {}, 0],
		[
			"it refuses before any run",
			HOSTED,
			(on: Machine) => ({ PI_HOST_RUNTIME: join(on.runtime, "none") }),
			1,
		],
	] as const)("says no such thing where %s", async (_, file, given, code) => {
		const on = await machine();
		const sha = await commit(on, [file], LANED_CHECK);
		const said = says();

		const answered = await judged(on, HOST_GATE, sha, 16, {
			HARNESS_GATE_LANE: said,
			...(typeof given === "function" ? given(on) : given),
		});

		expect(answered.code, answered.said).toBe(code);
		expect(
			existsSync(starts(said)),
			"a lane that ran no test:host said one starts",
		).toBe(false);
	});
});
