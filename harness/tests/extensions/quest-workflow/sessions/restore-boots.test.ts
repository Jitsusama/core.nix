/**
 * Reopening after more boots than one: what an earlier boot's end took
 * is still reopened, the restore file still lists it, nothing is
 * listed twice, and a session this machine's node holds is left alone.
 */
import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	pruneClosedRecords,
	readRecord,
	saveRecord,
} from "../../../../extensions/quest-workflow/sessions/records.ts";
import { refreshRestoreFile } from "../../../../extensions/quest-workflow/sessions/restore.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { restore } from "../../../../extensions/quest-workflow/verbs/queries.ts";
import type { LauncherCall } from "../../../../lib/internal/quest/reopening/hand-over.ts";
import { restoreFilePath } from "../../../../lib/internal/quest/reopening/restore-file.ts";
import { bootsEndedPath } from "../../../../lib/internal/quest/sessions/boots-kept.ts";
import {
	closeRecord,
	openRecord,
	reopenRecord,
} from "../../../../lib/internal/quest/sessions/session-registry.ts";
import { registerBuiltinTerminalDrivers } from "../../../../lib/terminal/index.ts";
import { createEnvGuard, succeeded } from "../_helpers.ts";

let tmpRoot: string;
const envGuard = createEnvGuard();
const kept = ["HOME", "XDG_STATE_HOME", "WEZTERM_PANE", "WEZTERM_UNIX_SOCKET"];
let before: (string | undefined)[] = [];

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "restore-boots-"));
	before = kept.map((name) => process.env[name]);
	process.env.HOME = tmpRoot;
	process.env.XDG_STATE_HOME = join(tmpRoot, "state");
	registerBuiltinTerminalDrivers();
});
afterEach(() => {
	kept.forEach((name, at) => {
		const value = before[at];
		if (value !== undefined) process.env[name] = value;
		else delete process.env[name];
	});
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

const FIRST_ENDED = "2026-12-01T10:00:00.000Z";
const SECOND_ENDED = "2026-12-17T10:00:00.000Z";

/** A session a boot's end took at `at`, whose log pi saved. */
function lost(
	sessionId: string,
	boot: string,
	at: string,
	reason: "signalled" | "parked" = "signalled",
) {
	const logs = join(tmpRoot, ".pi", "agent", "sessions", "--work--");
	mkdirSync(logs, { recursive: true });
	writeFileSync(
		join(logs, `2026-10-24T02-51-00-000Z_${sessionId}.jsonl`),
		"{}\n",
	);
	saveRecord(
		closeRecord(
			openRecord({
				sessionId,
				instanceId: "inst-gone",
				cwd: tmpRoot,
				process: {
					hostId: hostname(),
					pid: 4242,
					startToken: "Tue Oct 28 20:40:00 2026",
					bootToken: boot,
				},
				now: new Date("2026-11-30T08:00:00Z"),
			}),
			reason,
			new Date(at),
		),
	);
}

/** What the boot between kept of the first boot's end. */
function keptOfFirst() {
	const path = bootsEndedPath();
	mkdirSync(join(path, ".."), { recursive: true });
	writeFileSync(
		path,
		JSON.stringify({
			v: 1,
			boots: { "boot-one": { end: FIRST_ENDED, seenFrom: "boot-two" } },
			forgotten: [],
		}),
	);
}

/** The desktop's launcher, which starts each session handed to it. */
function launcher(): { opened: string[]; call: LauncherCall } {
	const opened: string[] = [];
	const call = async (argument: string) => {
		const { sessions } = JSON.parse(argument) as {
			sessions: { id: string }[];
		};
		for (const { id } of sessions) {
			opened.push(id);
			const record = readRecord(id);
			if (record) saveRecord(reopenRecord(record, { instanceId: "inst-back" }));
		}
		return "taken";
	};
	return { opened, call };
}

const state = () => createQuestState({ questsRoot: join(tmpRoot, "quests") });

/** The restore file as it stands. */
function restoreFile(): { boot?: string; sessions: { id: string }[] } {
	return JSON.parse(
		readFileSync(restoreFilePath(join(tmpRoot, "state")), "utf8"),
	);
}

/** The ids the restore file lists. */
const listed = (): string[] => restoreFile().sessions.map((entry) => entry.id);

describe("reopen-sessions after a second boot", () => {
	it("reopens what the first boot's end took beside the second's, each once", async () => {
		keptOfFirst();
		lost("first-lost", "boot-one", FIRST_ENDED);
		lost("first-asleep", "boot-one", "2026-12-01T07:00:00.000Z", "parked");
		lost("second-lost", "boot-two", SECOND_ENDED);
		const shell = launcher();

		refreshRestoreFile(join(tmpRoot, "quests"), join(tmpRoot, "state"));
		expect(listed().sort()).toEqual([
			"first-asleep",
			"first-lost",
			"second-lost",
		]);
		expect(restoreFile().boot, "named for the boot that ended last").toBe(
			"boot-two",
		);

		const result = succeeded(
			await restore(state(), { act: true, launcher: shell.call }),
		);

		expect([...shell.opened].sort()).toEqual(["first-lost", "second-lost"]);
		expect(result.message).toContain("Reopened 2 of 2 sessions");

		refreshRestoreFile(join(tmpRoot, "quests"), join(tmpRoot, "state"));
		expect(listed(), "those back are listed no more").toEqual(["first-asleep"]);
	});

	it("keeps past its thirty days the record of a session still offered", async () => {
		keptOfFirst();
		lost("first-lost", "boot-one", FIRST_ENDED);
		lost("second-lost", "boot-two", SECOND_ENDED);
		lost("let-go", "boot-zero", "2026-11-01T10:00:00.000Z");
		succeeded(await restore(state(), {}));

		pruneClosedRecords(0);

		expect(readRecord("first-lost")).toBeDefined();
		expect(readRecord("second-lost")).toBeDefined();
		expect(readRecord("let-go"), "one no boot's offer holds goes").toBe(
			undefined,
		);
	});

	it("starts none beside one its node says runs, is parked or was carried", async () => {
		const runs = "01a15f3a-2255-7463-9909-afa624b025f1";
		const carried = "01a15f3a-2255-7463-9909-afa624b025f2";
		const gone = "01a15f3a-2255-7463-9909-afa624b025f3";
		for (const id of [runs, carried, gone]) lost(id, "boot-two", SECOND_ENDED);
		const shell = launcher();
		const asked: string[][] = [];

		const result = succeeded(
			await restore(state(), {
				act: true,
				launcher: shell.call,
				node: async (ids) => {
					asked.push([...ids].sort());
					return new Map([
						[runs, "runs"],
						[carried, "carried"],
						[gone, "unknown"],
					]);
				},
			}),
		);

		expect(asked).toEqual([[runs, carried, gone].sort()]);
		expect(shell.opened).toEqual([gone]);
		expect(result.message).toContain(
			"Left alone, since this machine's node holds them:",
		);
		expect(result.message).toContain(`- ${runs} (it runs)`);
		expect(result.message).toContain(
			`- ${carried} (carried to another machine)`,
		);
	});

	it("goes by the records where its node can't say", async () => {
		const id = "01a15f3a-2255-7463-9909-afa624b025f4";
		lost(id, "boot-two", SECOND_ENDED);
		const shell = launcher();

		await restore(state(), {
			act: true,
			launcher: shell.call,
			node: async () => "no node's socket stands on this machine",
		});

		expect(shell.opened).toEqual([id]);
	});
});
