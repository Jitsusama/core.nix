/**
 * Whether a wake of a session landed parked on a worker machine would
 * come back as that session: what its launcher must say, and that the
 * record a carry laid is the one a start by its id is led to.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { wakeStrays } from "../../../../lib/internal/carry/parked-wake.ts";
import { sessionsDir } from "../../../../lib/internal/paths.ts";
import { sessionFolderOf } from "../../../../lib/internal/quest/reopening/carried.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-pi-wakes";

const made: string[] = [];
afterEach(() => removeAll(made));

/** What a worker machine's launcher says, as a session began with it. */
const SAYS = {
	MYCELIUM_WORKER_SOCKET: "/run/tern/worker.sock",
	PI_ROOM_KEEPS_SESSIONS: "1",
	PI_ROOM_BEGINS_CARRIED: "1",
};

/**
 * A session a carry laid on a machine: its tree, and its record in the
 * folder pi keeps for that tree, naming `runsIn` as where it runs.
 */
function laid(runsIn?: string) {
	const home = folder(made, "tern");
	const cwd = join(home, "src", "app");
	mkdirSync(cwd, { recursive: true });
	const kept = sessionFolderOf(sessionsDir(home), cwd);
	mkdirSync(kept, { recursive: true });
	const log = join(kept, `2026-12-18T14-00-00-000Z_${SESSION}.jsonl`);
	writeFileSync(
		log,
		`${JSON.stringify({ type: "session", id: SESSION, cwd: runsIn ?? cwd })}\n`,
	);
	return { session: SESSION, log, cwd, home };
}

describe("a wake of a session landed parked on a worker machine", () => {
	it("comes back as itself where its launcher keeps its record and begins a carried start where it arrived", () => {
		expect(wakeStrays({ ...laid(), env: SAYS })).toBeUndefined();
	});

	it("is judged by nothing off a worker machine, where no node keeps its hold", () => {
		expect(wakeStrays({ ...laid(), env: {} })).toBeUndefined();
	});

	it("would open an empty conversation where its launcher keeps none across a start", () => {
		const { PI_ROOM_KEEPS_SESSIONS: _, ...says } = SAYS;

		expect(wakeStrays({ ...laid(), env: says })).toContain(
			"keeps no record across a start",
		);
	});

	it("would miss its record where its launcher begins no carried start where it arrived", () => {
		const { PI_ROOM_BEGINS_CARRIED: _, ...says } = SAYS;

		expect(wakeStrays({ ...laid(), env: says })).toContain(
			"lies where a start made again on its room doesn't read it",
		);
	});

	it("would miss it where a start by its id is led to another folder than it lies in", () => {
		const one = laid();
		const elsewhere = join(one.home, "src", "other");
		mkdirSync(elsewhere);

		expect(wakeStrays({ ...laid(elsewhere), env: SAYS })).toContain(
			"lies where a start made again on its room doesn't read it",
		);
	});

	it("would begin nowhere where the folder it arrived in is gone", () => {
		const one = laid();

		expect(
			wakeStrays({ ...one, cwd: join(one.home, "gone"), env: SAYS }),
		).toContain("is gone");
	});
});
