/**
 * The machine's named wait programs reach the readers that judge a
 * command: the one that says whether a handed-off call claims heavy
 * work, and the one that says whether a carried call is a timer. Each
 * other case hands its programs in; these read them from the package
 * config and the file on disk, as a session does.
 */

import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createHeavyCalls } from "../../../../extensions/mesh-workflow/leases.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import {
	type CarriedShell,
	timerOfCarried,
} from "../../../../lib/internal/shell/carried.ts";
import { TIMER_WORK } from "../../../../lib/internal/shell/timer-work.ts";
import type { LeaseEvent } from "../../../../lib/mesh/lease.ts";

const BACKGROUND =
	"Running as background command j7. Its result will arrive as a message of its own when it ends.";

let root: string;
let program: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "wait-programs-wired-"));
	vi.stubEnv("XDG_CONFIG_HOME", root);
	program = join(root, "wait.sh");
	writeFileSync(program, "#!/bin/sh\nsleep 5\n");
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** Name `program` in the package config, by the sum its text has. */
function named(): void {
	const sha256 = createHash("sha256")
		.update("#!/bin/sh\nsleep 5\n")
		.digest("hex");
	const path = packageConfigPath();
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(
		path,
		JSON.stringify({
			sections: { waits: { programs: [{ path: program, sha256 }] } },
		}),
	);
}

/** What a hand-off of `command` to the background claims. */
function handedOff(command: string) {
	const events: LeaseEvent[] = [];
	const waiting = new Map<string, string>();
	const calls = createHeavyCalls(
		(event) => events.push(event),
		(said) => `why: ${said}`,
		[],
		waiting,
	);
	calls.called("1", command);
	calls.answered("1", [{ type: "text", text: BACKGROUND }]);
	return { events, waiting: [...waiting] };
}

/** A carried call that says it is a timer of `command`. */
function carried(command: string): CarriedShell {
	return {
		kind: "shell",
		keep: join(root, "kept"),
		pid: 1,
		mark: "mark",
		startedAt: 1000,
		timer: { kind: TIMER_WORK, command, startedAt: 1000 },
	};
}

describe("a wait on a program the machine's setting names", () => {
	it("claims no heavy work once handed off, and is a timer where it is carried", () => {
		named();
		const command = `bash ${program} skiff-build-1 300`;

		expect(handedOff(command)).toEqual({ events: [], waiting: [["1", "j7"]] });
		expect(timerOfCarried(carried(command))).toEqual({
			kind: TIMER_WORK,
			command,
			startedAt: 1000,
		});
	});

	it("is a command like any other where the setting names none", () => {
		const command = `bash ${program} skiff-build-1 300`;

		const { events, waiting } = handedOff(command);

		expect(waiting).toEqual([]);
		expect(events.length, "a lease taken for it").toBeGreaterThan(0);
		expect(timerOfCarried(carried(command))).toBeUndefined();
	});

	it("is a command like any other once its text is another", () => {
		named();
		writeFileSync(program, "#!/bin/sh\nmake\n");
		const command = `bash ${program} skiff-build-1 300`;

		expect(handedOff(command).waiting).toEqual([]);
		expect(timerOfCarried(carried(command))).toBeUndefined();
	});
});
