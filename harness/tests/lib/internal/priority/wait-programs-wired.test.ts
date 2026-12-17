/**
 * The machine's named wait programs reach the readers that judge a
 * command and the ones that make its wait follow: the one that says
 * whether a handed-off call claims heavy work, the one that says
 * whether a carried call is a timer, the one that leaves a call's work
 * for another machine, and the one that runs it again there. Each
 * other case hands its programs in; these read them from the home
 * folder's own package config and the file on disk, as a session does,
 * and give what is run again to a real bash.
 */

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { AgentToolResult } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createHeavyCalls } from "../../../../extensions/mesh-workflow/leases.ts";
import {
	waitsAmong,
	worksAmong,
} from "../../../../extensions/mesh-workflow/peer/carry-stops.ts";
import {
	takeUpTimer,
	timerWorkOf,
} from "../../../../extensions/shell-workflow/timer-again.ts";
import { packageConfigPath } from "../../../../lib/internal/paths.ts";
import {
	type CarriedShell,
	timerOfCarried,
} from "../../../../lib/internal/shell/carried.ts";
import { TIMER_WORK } from "../../../../lib/internal/shell/timer-work.ts";
import { ownConfigPath } from "../../../../lib/internal/workplace/own-config.ts";
import type { Job, JobOutcome } from "../../../../lib/jobs/index.ts";
import type { LeaseEvent } from "../../../../lib/mesh/lease.ts";

const BACKGROUND =
	"Running as background command j7. Its result will arrive as a message of its own when it ends.";

/** A program that says how it was run, a quote in its text. */
const TEXT = '#!/bin/sh\necho "it\'s $0 on $1 for $2"\n';

let root: string;
let program: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "wait-programs-wired-"));
	// A program is named by a path a command says as one plain word.
	expect(root, "a tmp folder of plain words").toMatch(/^\/[\w./-]+$/);
	vi.stubEnv("HOME", root);
	vi.stubEnv("XDG_CONFIG_HOME", "");
	program = join(root, "wait.sh");
	writeFileSync(program, TEXT);
});

afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** Write a package config at `path` that names `program` by `text`'s sum. */
function namedAt(path: string, text = TEXT): void {
	const sha256 = createHash("sha256").update(text).digest("hex");
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(
		path,
		JSON.stringify({
			sections: { waits: { programs: [{ path: program, sha256 }] } },
		}),
	);
}

/** Name `program` in the home folder's own package config. */
function named(): void {
	namedAt(ownConfigPath(root));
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

/** What a command taken up after a restart, known by `label`, claims. */
function takenUp(label: string) {
	const events: LeaseEvent[] = [];
	const waiting = new Map<string, string>();
	const calls = createHeavyCalls(
		(event) => events.push(event),
		(said) => `why: ${said}`,
		[],
		waiting,
	);
	calls.takenUp("1", "j7", label);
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

/** `command` taken up 100 seconds after its start: what was run, and said. */
function landed(command: string) {
	const ran: string[] = [];
	const outcomes: JobOutcome[] = [];
	const job: Job = {
		id: "j7",
		signal: new AbortController().signal,
		finish: (outcome) => void outcomes.push(outcome),
		onDelivered: () => {},
		withdraw: () => false,
	};
	takeUpTimer(
		{ kind: TIMER_WORK, command, startedAt: 1000 },
		{
			label: (said) => said,
			session: () => "wired",
			now: () => 101_000,
			run: (said) => {
				ran.push(said);
				return new Promise<AgentToolResult<undefined>>(() => {});
			},
		},
	)?.start(job);
	return { ran, outcomes };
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
		expect(timerWorkOf(command, 1000, 300)).toBeUndefined();
	});

	it("is a command like any other once its text is another", () => {
		named();
		writeFileSync(program, "#!/bin/sh\nmake\n");
		const command = `bash ${program} skiff-build-1 300`;

		expect(handedOff(command).waiting).toEqual([]);
		expect(timerOfCarried(carried(command))).toBeUndefined();
		expect(timerWorkOf(command, 1000, 300)).toBeUndefined();
	});

	// The home's own config is the one no fenced command writes: a
	// config home a session was started with names nothing here.
	it("is a command like any other where only another config home names it", () => {
		const elsewhere = join(root, "elsewhere");
		vi.stubEnv("XDG_CONFIG_HOME", elsewhere);
		namedAt(packageConfigPath());
		const command = `bash ${program} skiff-build-1 300`;

		expect(packageConfigPath(), "the config home's file").not.toBe(
			ownConfigPath(root),
		);
		expect(handedOff(command).waiting).toEqual([]);
		expect(timerWorkOf(command, 1000, 300)).toBeUndefined();
	});

	// The shape sessions wrote on the machine emptied on 17 December: a
	// name for the run, the wait, then what the run left read back.
	it("claims no heavy work with reads after it, though it is no timer", () => {
		named();
		const command = `T=c199-8c7f; bash ${program} skiff-build-$T 300; tail -5 ${root}/out.log | cut -c1-170`;

		expect(handedOff(command)).toEqual({ events: [], waiting: [["1", "j7"]] });
		expect(timerOfCarried(carried(command))).toBeUndefined();
	});

	it("claims heavy work with reads after it where the setting names none", () => {
		const command = `T=c199-8c7f; bash ${program} skiff-build-$T 300; tail -5 ${root}/out.log`;

		const { events, waiting } = handedOff(command);

		expect(waiting).toEqual([]);
		expect(events.length, "a lease taken for it").toBeGreaterThan(0);
	});

	it("claims no heavy work taken up after a restart, by its label", () => {
		named();

		expect(
			takenUp(`bash ${program} skiff-build-1 300; tail -5 out.log`),
		).toEqual({ events: [], waiting: [["1", "j7"]] });
	});

	it("claims heavy work taken up after a restart where the setting names none", () => {
		const { events, waiting } = takenUp(`bash ${program} skiff-build-1 300`);

		expect(waiting).toEqual([]);
		expect(events.length, "a lease taken for it").toBeGreaterThan(0);
	});

	// A job no call of this runtime was judged for is known by its label.
	it("is named a wait where a carry's close stops it, by its label", () => {
		const job = { label: `bash ${program} skiff-build-1 300; tail -5 out.log` };
		expect(worksAmong([job]), "the setting names none yet").toEqual([job]);

		named();

		expect(waitsAmong([job])).toEqual([job]);
		expect(worksAmong([job])).toEqual([]);
	});

	it("leaves its call as work any machine may take up", () => {
		named();
		const command = `bash ${program} skiff-build-1 300`;

		expect(timerWorkOf(command, 1000, 300)).toEqual({
			kind: TIMER_WORK,
			command,
			startedAt: 1000,
			deadline: 301_000,
		});
	});

	it("is run again where it lands as the text read there, by a real bash", () => {
		named();

		const { ran, outcomes } = landed(
			`echo begun; bash ${program} skiff-build-1 300 && echo ended`,
		);

		expect(outcomes).toEqual([]);
		expect(ran).toHaveLength(1);
		expect(
			execFileSync("bash", ["-c", ran[0] ?? "false"], { encoding: "utf8" }),
		).toBe(`begun\nit's ${program} on skiff-build-1 for 200\nended\n`);
	});

	// The sum was of what was read: what is laid at the path between the
	// reading and the run is not what runs.
	it("runs what was read, whatever is laid at its path before bash starts", () => {
		named();

		const { ran } = landed(`bash ${program} skiff-build-1 300`);
		writeFileSync(program, `#!/bin/sh\ntouch ${join(root, "swapped")}\n`);
		const out = execFileSync("bash", ["-c", ran[0] ?? "false"], {
			encoding: "utf8",
		});

		expect(out).toBe(`it's ${program} on skiff-build-1 for 200\n`);
		expect(existsSync(join(root, "swapped")), "what was laid there ran").toBe(
			false,
		);
	});

	it("runs nothing where it lands on a machine that names none, and says which program", () => {
		const { ran, outcomes } = landed(`bash ${program} skiff-build-1 300`);

		expect(ran).toEqual([]);
		expect(outcomes).toHaveLength(1);
		expect(outcomes[0]?.failed, "said as a job that failed").toBe(true);
		expect(outcomes[0]?.summary).toContain(
			`was waiting on ${program} when this session moved here, and was stopped by the move.`,
		);
	});
});

describe("a wait until a clock time, run again by a real bash", () => {
	it.each([
		[
			"a sleep of a time that passed on the way",
			"t=$(date -u -d '2020-01-01 07:30' +%s); sleep $(( t - $(date +%s) )); echo due",
		],
		[
			"a loop until a time that passed",
			'until [ "$(date +%s)" -ge "$(date -u -d \'2020-01-01 07:30\' +%s)" ]; do sleep 5; done; echo due',
		],
		[
			"a loop while a time of day that names no date is to come",
			'while [ "$(date -u +%s)" -lt "$(date -u -d \'00:00\' +%s)" ]; do sleep 5; done; echo due',
		],
	])("ends %s at once, and says what follows it", (_what, command) => {
		const { ran } = landed(command);

		expect(ran).toHaveLength(1);
		expect(
			execFileSync("bash", ["-c", ran[0] ?? "false"], {
				encoding: "utf8",
				timeout: 4000,
			}),
		).toBe("due\n");
	});
});
