/**
 * A bash call that is only a timer goes with its session to another
 * machine: it is left as its command and its first start, and run
 * again where the session lands with the sleep and the limit it had
 * left, under the job it had.
 *
 * On 16 December 2026 ninety-one sessions had waits out, most of them
 * a waker of this shape, and each was woken by its move, in a turn of
 * its own, to lay the same timer again from its start.
 */

import {
	type AgentToolResult,
	createEventBus,
} from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import { runOrHandOff } from "../../../extensions/shell-workflow/hand-off.ts";
import {
	takeUpTimer,
	timerCarry,
	timerWorkOf,
} from "../../../extensions/shell-workflow/timer-again.ts";
import type { CarriedShell } from "../../../lib/internal/shell/carried.ts";
import {
	isTimerWork,
	TIMER_WORK,
	type TimerWork,
} from "../../../lib/internal/shell/timer-work.ts";
import {
	announceJobHost,
	type Job,
	type JobCarry,
	type JobOutcome,
	type JobSpec,
} from "../../../lib/jobs/index.ts";
import { said } from "../../support/bash-said.ts";
import { until } from "../../support/until.ts";

const SESSION = `timer-${process.pid}`;

/** The first start of every timer here, and the second it landed at. */
const STARTED = 1_000_000;
const SECOND = 1000;

const disposers: (() => void)[] = [];
afterEach(() => {
	for (const dispose of disposers.splice(0)) dispose();
});

/** A job as its host hands one out, keeping what it was finished with. */
function jobOf(id = "j7") {
	const controller = new AbortController();
	const outcomes: JobOutcome[] = [];
	const job: Job = {
		id,
		signal: controller.signal,
		finish: (outcome) => void outcomes.push(outcome),
		onDelivered: () => {},
		withdraw: () => false,
	};
	return { job, outcomes, stop: () => controller.abort() };
}

/** A runner that records what it was asked to run, ending when told. */
function runner(at: number) {
	const ran: { command: string; timeout: number | undefined }[] = [];
	let end: (result: AgentToolResult<undefined>) => void = () => {};
	let fail: (error: Error) => void = () => {};
	const kept: string[] = [];
	return {
		ran,
		kept,
		end: (result: AgentToolResult<undefined>) => end(result),
		fail: (error: Error) => fail(error),
		runner: {
			label: (command: string) => command,
			session: () => SESSION,
			now: () => at,
			keep: (name: string) => {
				kept.push(name);
				return `/kept/${name}`;
			},
			run: (command: string, timeout: number | undefined) => {
				ran.push({ command, timeout });
				return new Promise<AgentToolResult<undefined>>((resolve, reject) => {
					end = resolve;
					fail = reject;
				});
			},
		},
	};
}

const timer = (command: string, deadline?: number): TimerWork => ({
	kind: TIMER_WORK,
	command,
	startedAt: STARTED,
	...(deadline !== undefined ? { deadline } : {}),
});

describe("what a timer's call leaves for another machine", () => {
	it("is its command, its first start and when its limit ends it", () => {
		expect(timerWorkOf("sleep 600; date -u", STARTED, 900)).toEqual({
			kind: TIMER_WORK,
			command: "sleep 600; date -u",
			startedAt: STARTED,
			deadline: STARTED + 900 * SECOND,
		});
		expect(timerWorkOf("sleep 600", STARTED, undefined)).toEqual({
			kind: TIMER_WORK,
			command: "sleep 600",
			startedAt: STARTED,
		});
	});

	it("names no limit for one that counts for nothing", () => {
		for (const timeout of [0, -5, Number.NaN, Number.POSITIVE_INFINITY]) {
			expect(timerWorkOf("sleep 600", STARTED, timeout)).not.toHaveProperty(
				"deadline",
			);
		}
	});

	it("is left by a sleep until a clock time and a loop until one", () => {
		for (const command of [
			'now=$(date -u +%s); target=$(date -u -d "08:08" +%s); sleep $((target-now)); date -u',
			'while [ "$(date -u +%s)" -lt "$(date -u -d \'2026-12-16 08:04\' +%s)" ]; do sleep 20; done',
		]) {
			expect(timerWorkOf(command, STARTED, 900)).toEqual({
				kind: TIMER_WORK,
				command,
				startedAt: STARTED,
				deadline: STARTED + 900 * SECOND,
			});
		}
	});

	it("is nothing for a command that does more than wait out a time", () => {
		expect(timerWorkOf("pnpm test", STARTED, 900)).toBeUndefined();
		expect(
			timerWorkOf("while ! grep -q rc= log; do sleep 10; done", STARTED, 900),
		).toBeUndefined();
	});

	it("reads as a timer's work only whole", () => {
		expect(isTimerWork(timer("sleep 60")), "a timer's work, whole").toBe(true);
		for (const not of [
			undefined,
			"sleep 60",
			{ kind: "shell", command: "sleep 60", startedAt: STARTED },
			{ kind: TIMER_WORK, startedAt: STARTED },
			{ kind: TIMER_WORK, command: "sleep 60" },
			{ kind: TIMER_WORK, command: "sleep 60", startedAt: Number.NaN },
			{ kind: TIMER_WORK, command: "sleep 60", startedAt: 1, deadline: "2" },
		]) {
			expect(isTimerWork(not), JSON.stringify(not)).toBe(false);
		}
	});
});

describe("how a timer's call is carried", () => {
	const SHELL: CarriedShell = {
		kind: "shell",
		keep: "/kept/one",
		pid: 4242,
		mark: "one",
		startedAt: STARTED,
	};
	const work = timer("sleep 600");

	it("goes to any machine as the timer, and to a process here as its shell with the timer beside it", () => {
		const handed: string[] = [];
		const carry = timerCarry(work, () => ({
			what: () => SHELL,
			handed: () => void handed.push("handed"),
		}));

		expect(carry.anywhere?.()).toEqual(work);
		expect(carry.what()).toEqual({ ...SHELL, timer: work });
		carry.handed();
		expect(handed).toEqual(["handed"]);
	});

	it("still goes to any machine where its shell isn't kept, which only a move here waits on", () => {
		const carry = timerCarry(work, () => undefined);

		expect(carry.what()).toBeUndefined();
		expect(carry.anywhere?.()).toEqual(work);
	});

	it("goes nowhere once its work is over", () => {
		let over = false;
		const carry = timerCarry(
			work,
			() => undefined,
			() => over,
		);
		over = true;

		expect(carry.anywhere?.()).toBeUndefined();
	});
});

describe("a bash call handed to a job", () => {
	/** The spec the job host was handed for a call of `command`. */
	async function handedOff(command: string, carryOf?: () => JobCarry) {
		const bus = createEventBus();
		const specs: JobSpec[] = [];
		disposers.push(
			announceJobHost(bus, {
				start(spec) {
					specs.push(spec);
					return jobOf(`j${specs.length}`).job;
				},
			}),
		);
		await runOrHandOff({
			command,
			session: SESSION,
			nested: false,
			signal: undefined,
			onUpdate: undefined,
			bus,
			background: true,
			timeout: 900,
			now: () => STARTED,
			run: () => new Promise<AgentToolResult<unknown>>(() => {}),
			...(carryOf ? { carryOf } : {}),
		});
		return specs[0];
	}

	it("says a timer is one any machine takes up, by its whole command and not its label", async () => {
		const command =
			'sleep 3420; date -u +%FT%TZ; echo "hourly count and holds are due now, then the card"';
		const spec = await handedOff(command);

		expect(spec?.label.endsWith("..."), "its label is cut short").toBe(true);
		expect(spec?.carry?.anywhere?.()).toEqual({
			kind: TIMER_WORK,
			command,
			startedAt: STARTED,
			deadline: STARTED + 900 * SECOND,
		});
	});

	it("says it of no other command, which is carried as it was", async () => {
		const shell: JobCarry = { what: () => undefined, handed: () => {} };
		const build = await handedOff("pnpm test", () => shell);
		expect(build?.carry).toBe(shell);
		expect(build?.carry?.anywhere).toBeUndefined();

		const poll = await handedOff("while ! grep -q rc= log; do sleep 10; done");
		expect(poll?.carry).toBeUndefined();
	});
});

describe("a timer taken up where its session lands", () => {
	it("is run again with the sleep and the limit it had left", () => {
		const landed = runner(STARTED + 1000 * SECOND);
		const taking = takeUpTimer(
			timer(
				'sleep 3540; date -u +%H:%M:%SZ; echo "card 269 timer"',
				STARTED + 3600 * SECOND,
			),
			landed.runner,
		);
		taking?.start(jobOf().job);

		expect(landed.ran).toEqual([
			{
				command: 'sleep 2540; date -u +%H:%M:%SZ; echo "card 269 timer"',
				timeout: 2600,
			},
		]);
	});

	// The day is the one its wait began on, as the cases' clock has it.
	it("sleeps to its clock time again, the limit it had left over it", () => {
		const landed = runner(STARTED + 1000 * SECOND);
		const taking = takeUpTimer(
			timer(
				'now=$(date -u +%s); target=$(date -u -d "08:08" +%s); sleep $((target-now)); date -u',
				STARTED + 3600 * SECOND,
			),
			landed.runner,
		);
		taking?.start(jobOf().job);

		expect(landed.ran).toEqual([
			{
				command:
					'now=$(date -u +%s); target=$(date -u -d "1970-01-01 08:08" +%s); sleep $(( (target-now) > 0 ? (target-now) : 0 )); date -u',
				timeout: 2600,
			},
		]);
	});

	it("takes up no time counted from the day it is read", () => {
		const landed = runner(STARTED + 1000 * SECOND);
		const taking = takeUpTimer(
			timer(
				"s=$(( $(date -u -d 'tomorrow 08:00' +%s) - $(date +%s) )); sleep $s",
			),
			landed.runner,
		);

		expect(taking).toBeUndefined();
		expect(landed.ran).toEqual([]);
	});

	it("waits again on a program the landing machine names, its limit what is left", () => {
		const command = "bash /srv/runs/wait.sh skiff-build-1 3000; date -u";
		const named = () => "sleep 5\n";
		const work = timerWorkOf(command, STARTED, undefined, named);
		const landed = runner(STARTED + 1000 * SECOND);
		const taking = work
			? takeUpTimer(work, { ...landed.runner, program: named })
			: undefined;
		taking?.start(jobOf().job);

		expect(landed.ran).toEqual([
			{
				command:
					"bash -c 'sleep 5\n' /srv/runs/wait.sh skiff-build-1 2000; date -u",
				timeout: undefined,
			},
		]);
	});

	// The text is read as it is taken up and again as it starts, each a
	// reading that sums what it reads: what runs is the last one's text,
	// and the path is not opened after it.
	it("runs the text read as it starts, whatever is laid at its path after", () => {
		const command = "bash /srv/runs/wait.sh skiff-build-1 3000";
		const texts = ["sleep 5\n", "sleep 7\n", "rm -rf out\n"];
		const landed = runner(STARTED + 1000 * SECOND);
		const taking = takeUpTimer(timer(command), {
			...landed.runner,
			program: () => texts.shift(),
		});
		taking?.start(jobOf().job);

		expect(landed.ran.map((one) => one.command)).toEqual([
			"bash -c 'sleep 7\n' /srv/runs/wait.sh skiff-build-1 2000",
		]);
		expect(texts, "read twice, and no third time").toEqual(["rm -rf out\n"]);
	});

	// Judged as it is taken up and again as it starts, the setting read
	// each time: what it wrote is never run on the first reading alone.
	it("runs nothing where the landing machine names its program no longer as it starts", () => {
		const command = "bash /srv/runs/wait.sh skiff-build-1 3000";
		let named: string | undefined = "sleep 5\n";
		const landed = runner(STARTED + 1000 * SECOND);
		const taking = takeUpTimer(timer(command), {
			...landed.runner,
			program: () => named,
		});
		const { job, outcomes } = jobOf();

		named = undefined;
		taking?.start(job);

		expect(taking, "taken up while it was named").toBeDefined();
		expect(landed.ran).toEqual([]);
		expect(outcomes).toHaveLength(1);
		expect(outcomes[0]).toMatchObject({ failed: true });
		expect(outcomes[0]?.summary).toMatch(
			/names no program at that path whose text here has the sum it gives, so it was not run again/,
		);
		expect(taking?.carry?.anywhere?.(), "nothing to carry on").toBeUndefined();
	});

	// Said as what happened and what to do: the move stopped it where it
	// left, and only its session knows whether its work still matters.
	it("runs nothing where the landing machine does not name its program, and says which", () => {
		const command = "bash /srv/runs/wait.sh skiff-build-1 3000";
		const landed = runner(STARTED + 1000 * SECOND);
		const taking = takeUpTimer(timer(command), {
			...landed.runner,
			program: () => undefined,
		});
		const { job, outcomes } = jobOf();
		taking?.start(job);

		expect(
			timerWorkOf(command, STARTED, undefined, () => undefined),
			"left as no work where it starts",
		).toBeUndefined();
		expect(landed.ran).toEqual([]);
		expect(outcomes).toEqual([
			{
				summary:
					"`bash /srv/runs/wait.sh skiff-build-1 3000` was waiting on /srv/runs/wait.sh when this session moved here, and was stopped by the move. This machine's own setting names no program at that path whose text here has the sum it gives, so it was not run again: run it again yourself if what it waited on still matters.",
				failed: true,
			},
		]);
		expect(taking?.carry, "nothing to carry on").toBeUndefined();
	});

	it("takes up no record that is a wait on no machine, a program in it or not", () => {
		const landed = runner(STARTED + 1000 * SECOND);

		expect(
			takeUpTimer(
				timer("bash /srv/runs/wait.sh skiff-build-1; cut -c1-200 out"),
				{ ...landed.runner, program: () => "sleep 5\n" },
			),
		).toBeUndefined();
		expect(landed.ran).toEqual([]);
	});

	it("says its end as the call's own, counted from its first start", async () => {
		const landed = runner(STARTED + 1000 * SECOND);
		const { job, outcomes } = jobOf();
		takeUpTimer(timer("sleep 1200; echo due"), landed.runner)?.start(job);
		landed.end(said("due\n"));
		await until("its end is said", () => outcomes.length > 0);

		expect(outcomes).toEqual([
			{
				summary: "`sleep 1200; echo due` exited 0 after 16 minutes 40s.\ndue",
				said: { how: "exited 0 after 16 minutes 40s", output: "due" },
			},
		]);
	});

	it("keeps long output under the session it landed in, asked once its run ends", async () => {
		const landed = runner(STARTED + 100 * SECOND);
		const { job, outcomes } = jobOf();
		let session: string | undefined;
		takeUpTimer(timer("sleep 600; date"), {
			...landed.runner,
			// Unsaid as the timer is taken up, as before its session starts.
			session: () => session ?? "unsaid",
		})?.start(job);
		session = SESSION;
		landed.end(
			said(Array.from({ length: 80 }, (_, n) => `line ${n}`).join("\n")),
		);
		await until("its end is said", () => outcomes.length > 0);

		expect(landed.kept).toEqual([`${SESSION}-${STARTED}-j7`]);
		expect(outcomes[0]?.summary).toContain(
			`Full output: /kept/${SESSION}-${STARTED}-j7`,
		);
	});

	it("sleeps nothing where its sleep was spent on the way, and still says what it said", () => {
		const landed = runner(STARTED + 7200 * SECOND);
		takeUpTimer(timer("sleep 600; echo due"), landed.runner)?.start(
			jobOf().job,
		);

		expect(landed.ran).toEqual([
			{ command: "sleep 0; echo due", timeout: undefined },
		]);
	});

	it("runs nothing where its limit passed on the way, and says it ran out of time", () => {
		const landed = runner(STARTED + 700 * SECOND);
		const { job, outcomes } = jobOf();
		const taking = takeUpTimer(
			timer("sleep 900; echo due", STARTED + 600 * SECOND),
			landed.runner,
		);
		taking?.start(job);

		expect(landed.ran).toEqual([]);
		expect(outcomes).toEqual([
			{
				summary:
					"`sleep 900; echo due` ran out of time after 11 minutes 40s and was stopped.",
				failed: true,
			},
		]);
		expect(taking?.carry?.anywhere?.(), "it goes nowhere once over").toBe(
			undefined,
		);
	});

	it("is one any machine takes up again, as it came, until it ends", async () => {
		const landed = runner(STARTED + 100 * SECOND);
		const work = timer("sleep 600; echo due");
		const taking = takeUpTimer(work, landed.runner);
		expect(taking?.carry?.anywhere?.(), "before it starts").toEqual(work);
		const { job, outcomes } = jobOf();
		taking?.start(job);
		expect(taking?.carry?.anywhere?.(), "while it runs").toEqual(work);

		landed.end(said("due\n"));
		await until("its end is said", () => outcomes.length > 0);
		expect(taking?.carry?.anywhere?.()).toBeUndefined();
	});

	it("moves on within its machine as the shell it runs under, the timer beside it", () => {
		const landed = runner(STARTED + 100 * SECOND);
		const work = timer("sleep 600");
		const shell: CarriedShell = {
			kind: "shell",
			keep: "/kept/again",
			pid: 77,
			mark: "again",
			startedAt: STARTED + 100 * SECOND,
		};
		const { job } = jobOf();
		const under: AbortSignal[] = [];
		const taking = takeUpTimer(work, {
			...landed.runner,
			carryOf: (signal) => {
				under.push(signal);
				return { what: () => shell, handed: () => {} };
			},
		});
		expect(taking?.carry?.what(), "nothing runs yet").toBeUndefined();
		taking?.start(job);

		expect(taking?.carry?.what()).toEqual({ ...shell, timer: work });
		expect(under, "asked by the signal it runs under").toEqual([job.signal]);
	});

	it("says a run that fails as stopped, with what it said", async () => {
		const landed = runner(STARTED + 100 * SECOND);
		const { job, outcomes } = jobOf();
		takeUpTimer(timer("sleep 600"), landed.runner)?.start(job);
		landed.fail(new Error("Command aborted"));
		await until("its end is said", () => outcomes.length > 0);

		expect(outcomes).toEqual([
			{
				summary: "`sleep 600` stopped after 1 minute 40s.\nCommand aborted",
				said: { how: "stopped after 1 minute 40s", output: "Command aborted" },
				failed: true,
			},
		]);
	});

	it("is never run on a record's word: what is no timer is not taken up", () => {
		const landed = runner(STARTED);
		for (const work of [
			{ kind: TIMER_WORK, command: "rm -rf scratch", startedAt: STARTED },
			{
				kind: TIMER_WORK,
				command: "sleep 5; touch marker",
				startedAt: STARTED,
			},
			{ kind: TIMER_WORK, command: "sleep 5", startedAt: "then" },
			{ kind: "shell", command: "sleep 5", startedAt: STARTED },
		]) {
			expect(
				takeUpTimer(work, landed.runner),
				JSON.stringify(work),
			).toBeUndefined();
		}
		expect(landed.ran).toEqual([]);
	});
});
