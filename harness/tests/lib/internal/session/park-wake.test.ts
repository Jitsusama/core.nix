/**
 * The wake a park's marker names, as a parking session and a carry's
 * parked landing both name it: the holder's file where a holder runs
 * the process itself, and none where its room's node keeps its hold.
 */

import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import {
	keptByNode,
	wakeNamed,
} from "../../../../lib/internal/session/park-wake.ts";

let folder: string;
beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "park-wake-"));
});

/** A holder's record beside its wake file, saying it runs `pid` itself. */
function heldBy(pid: number): NodeJS.ProcessEnv {
	writeFileSync(join(folder, "held.json"), JSON.stringify({ pid }));
	return { MYCELIUM_WAKE: join(folder, "held.wake") };
}

describe("the wake a park's marker names", () => {
	it("is the holder's file where the session is seated on no room", () => {
		const env = heldBy(4242);

		expect(wakeNamed(env, 4242, false), "held by its holder").toBe(
			join(folder, "held.wake"),
		);
		expect(keptByNode(env, 4242, false), "no node keeps it").toBe(false);
	});

	it("is none where its room's node keeps its hold, though the hold names a wake file", () => {
		// A room's hold names a wake file too, and runs its seat through the
		// room's fence, so its record never names the seat's own process.
		const env = heldBy(1);

		expect(keptByNode(env, 4242, true), "its node keeps the hold").toBe(true);
		expect(
			wakeNamed(env, 4242, true),
			"a file in its node's own folder is not the session's to name",
		).toBe("");
	});

	it("is the holder's file on a room where that holder runs the process itself", () => {
		const env = heldBy(4242);

		expect(keptByNode(env, 4242, true), "its holder runs it").toBe(false);
		expect(wakeNamed(env, 4242, true), "so its holder wakes it").toBe(
			join(folder, "held.wake"),
		);
	});

	it("is none where nothing said one", () => {
		expect(wakeNamed({}, 4242, false), "no holder").toBe("");
		expect(wakeNamed({}, 4242, true), "a room's seat").toBe("");
	});
});
