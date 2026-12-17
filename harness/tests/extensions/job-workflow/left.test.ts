/**
 * What the job workflow leaves in a session's log as a carry takes it
 * to another machine, and which of its waits it says such a carry
 * loses nothing of.
 *
 * On 15 December 2026 the program that empties a machine passed over
 * one session 68 times for a command it had out that only waited. A
 * carry stopped such a command and named it in a note that began no
 * turn, so the session rested where it landed with nothing to begin
 * the turn its wait would have begun.
 */

import { EventEmitter } from "node:events";
import { describe, expect, it } from "vitest";
import {
	CARRIED_ENTRY,
	TAKEN_ENTRY,
} from "../../../extensions/job-workflow/moved.ts";
import {
	takeUpTimer,
	timerCarry,
} from "../../../extensions/shell-workflow/timer-again.ts";
import type { CarriedShell } from "../../../lib/internal/shell/carried.ts";
import {
	TIMER_WORK,
	type TimerWork,
} from "../../../lib/internal/shell/timer-work.ts";
import { JOBS_TAKEN_UP } from "../../../lib/jobs/host.ts";
import { findJobHost, type JobSpec } from "../../../lib/jobs/index.ts";
import { leaveEnds } from "../../../lib/jobs/leaving.ts";
import { takesUpCarried } from "../../../lib/jobs/take-up.ts";
import { waitsOf } from "../../../lib/jobs/waits.ts";
import {
	type CutOffSession,
	activate as started,
} from "./support/cut-off-session.ts";

/** A session on the job workflow whose log starts as `log`. */
const activate = (log: unknown[] = []) => started(log, new EventEmitter());

/** What `session` appended, as the entries a copy of its log holds. */
function logOf(session: CutOffSession): unknown[] {
	return session.appended.map(({ type, data }) => ({
		type: "custom",
		customType: type,
		data,
	}));
}

/** What `session` appended as entries typed `type`, each as its data. */
function entries(session: CutOffSession, type: string): unknown[] {
	return session.appended
		.filter((entry) => entry.type === type)
		.map((entry) => entry.data);
}

/** The work a kept command hands on, but for where it is kept. */
const WORK = { kind: "shell", pid: 4242, startedAt: 1 } as const;

const END = {
	jobId: "j7",
	label: "sleep 600",
	text: "The carry to m2 stopped `sleep 600`, a command that only waited.",
};

describe("a carry to another machine, as the job workflow answers it", () => {
	it("writes each end where the session's next start says it, in a turn", async () => {
		const leaving = activate();
		await leaving.fire("session_start", { reason: "startup" });

		const back = leaveEnds(leaving.events, "s1", [END]);
		expect(back, "how to take it back").toBeTypeOf("function");
		expect(entries(leaving, CARRIED_ENTRY)).toEqual([
			{ at: expect.any(Number), jobs: [], results: [END] },
		]);
		expect(leaving.said, "nothing is said where it leaves").toEqual([]);

		// The log as it was copied, opened on the machine it landed on.
		const landed = activate(logOf(leaving));
		await landed.fire("session_start", { reason: "startup" });
		expect(landed.said.join("\n"), "said, which begins a turn").toContain(
			END.text,
		);
	});

	it("writes with them a result that finished and was not yet said", async () => {
		const leaving = activate();
		await leaving.fire("session_start", { reason: "startup" });
		leaving.session.busy = true;
		findJobHost(leaving.events)
			?.start({ kind: "shell", label: "merge-net needs" })
			.finish({ summary: "`merge-net needs` exited 0 after 4m" });

		expect(leaveEnds(leaving.events, "s1", [])).toBeTypeOf("function");
		const landed = activate(logOf(leaving));
		await landed.fire("session_start", { reason: "startup" });
		expect(landed.said.join("\n")).toContain(
			"`merge-net needs` exited 0 after 4m",
		);
	});

	it("takes back what it wrote for a carry that didn't go", async () => {
		const staying = activate();
		await staying.fire("session_start", { reason: "startup" });

		leaveEnds(staying.events, "s1", [END])?.();
		expect(entries(staying, TAKEN_ENTRY), "taken, as one said").toHaveLength(1);

		// Its jobs still run here: a later start on this log says no end.
		const again = activate(logOf(staying));
		await again.fire("session_start", { reason: "startup" });
		expect(again.said).toEqual([]);
	});

	it("writes nothing with no end and nothing unsaid, or for another session, or once closed", async () => {
		const session = activate();
		await session.fire("session_start", { reason: "startup" });

		expect(leaveEnds(session.events, "s1", [])).toBeUndefined();
		expect(leaveEnds(session.events, "s2", [END])).toBeUndefined();
		await session.fire("session_shutdown", { reason: "quit" });
		expect(leaveEnds(session.events, "s1", [END])).toBeUndefined();
		expect(session.appended).toEqual([]);
	});
});

describe("a job whose work any machine takes up, as a carry leaves it", () => {
	/** What a wait for word hands on, as its extension reads it. */
	const WAIT = { kind: "mesh-sense-wait", until: 9, cell: "CELL" } as const;
	/** The same as another machine takes it up, with nothing of this node's. */
	const ELSEWHERE = { ...WAIT, cell: "CELL", elsewhere: true } as const;
	const LABEL = "word of 2 senses";

	/** A session whose host runs one such job, and what its carry was told. */
	async function waiting(what: () => typeof WAIT | undefined = () => WAIT) {
		const session = activate();
		await session.fire("session_start", { reason: "startup" });
		const handed: string[] = [];
		const job = findJobHost(session.events)?.start({
			kind: "sense",
			label: LABEL,
			toolCallId: "call-1",
			carry: {
				anywhere: () => what() && ELSEWHERE,
				what,
				handed: () => handed.push("handed"),
			},
		});
		return { session, handed, id: job?.id };
	}

	/** The log `left` wrote, opened where it landed; the jobs run again there. */
	async function landedOn(left: CutOffSession) {
		const landed = activate(logOf(left));
		const again: string[] = [];
		takesUpCarried(landed.events, WAIT.kind, (work) =>
			work.cell === WAIT.cell
				? { start: (job) => void again.push(job.id) }
				: undefined,
		);
		await landed.fire("session_start", { reason: "startup" });
		return { landed, again };
	}

	it("is left as its work, unhanded, and run again under its id where the session lands", async () => {
		const { session, handed, id } = await waiting();

		expect(leaveEnds(session.events, "s1", [])).toBeTypeOf("function");
		expect(entries(session, CARRIED_ENTRY)).toEqual([
			{
				at: expect.any(Number),
				jobs: [
					{
						id,
						kind: "sense",
						label: LABEL,
						toolCallId: "call-1",
						work: ELSEWHERE,
					},
				],
				results: [],
			},
		]);
		expect(handed, "the carry's close stops it here").toEqual([]);

		const { landed, again } = await landedOn(session);
		expect(again, "run again, under the id it had").toEqual([id]);
		expect(findJobHost(landed.events)?.running?.()).toEqual([
			{ id, kind: "sense", label: LABEL },
		]);
		expect(landed.said, "no end is said of it").toEqual([]);
	});

	it("is not run again from a record taken back, for a carry that didn't go", async () => {
		const { session } = await waiting();

		leaveEnds(session.events, "s1", [])?.();
		expect((await landedOn(session)).again).toEqual([]);
	});

	it("is no job of this machine alone, and none with no work to hand on now", async () => {
		const { session } = await waiting(() => undefined);
		findJobHost(session.events)?.start({
			kind: "subagent",
			label: "a fleet",
			carry: { what: () => WAIT, handed: () => {} },
		});

		expect(leaveEnds(session.events, "s1", [])).toBeUndefined();
		expect(session.appended).toEqual([]);
	});

	it("is no job that ended, whose result is left to be said as any is", async () => {
		const session = activate();
		await session.fire("session_start", { reason: "startup" });
		session.session.busy = true;
		findJobHost(session.events)
			?.start({
				kind: "sense",
				label: LABEL,
				carry: {
					anywhere: () => ELSEWHERE,
					what: () => WAIT,
					handed: () => {},
				},
			})
			.finish({ summary: "Word came of one sense." });

		expect(leaveEnds(session.events, "s1", [])).toBeTypeOf("function");
		expect(entries(session, CARRIED_ENTRY)).toEqual([
			expect.objectContaining({ jobs: [], results: [expect.anything()] }),
		]);
	});

	it("is said as one a carry to another machine loses nothing of, while it has work to hand on", async () => {
		const { session } = await waiting();
		expect(waitsOf(session.events, "s1")).toEqual([
			expect.objectContaining({ label: LABEL, laidAgain: true }),
		]);

		const none = await waiting(() => undefined);
		expect(waitsOf(none.session.events, "s1")?.[0]).not.toHaveProperty(
			"laidAgain",
		);
	});
});

describe("a timer's call, as a carry leaves it", () => {
	/** Cut as a job's label is, so nothing in it reads whole as a wait. */
	const LABEL = "sleep 3420; date -u +%FT%TZ; echo ...";
	const TIMER: TimerWork = {
		kind: TIMER_WORK,
		command: 'sleep 3420; date -u +%FT%TZ; echo "the hourly count is due"',
		startedAt: 1_000_000,
	};

	/** A session whose bash handed one timer to its job host. */
	async function sleeping() {
		const session = activate();
		await session.fire("session_start", { reason: "startup" });
		const job = findJobHost(session.events)?.start({
			kind: "shell",
			label: LABEL,
			toolCallId: "call-1",
			carry: timerCarry(TIMER, () => undefined),
		});
		return { session, id: job?.id };
	}

	it("is said as one a carry loses nothing of, though its label is cut short and its shell isn't kept", async () => {
		const { session, id } = await sleeping();

		expect(waitsOf(session.events, "s1")).toEqual([
			expect.objectContaining({ job: id, label: LABEL, laidAgain: true }),
		]);
		expect(findJobHost(session.events)?.running?.()).toEqual([
			{ id, kind: "shell", label: LABEL, again: true },
		]);
	});

	it("holds no carry that leaves the machine, and still holds a move within it", async () => {
		// Said laid again and then refused each order, a mover orders it
		// for ever (our own council, 16 December).
		const { session, id } = await sleeping();
		const host = findJobHost(session.events);

		expect(host?.holds?.(undefined, true)).toEqual([]);
		expect(host?.holds?.()).toEqual([{ id, kind: "shell", label: LABEL }]);
	});

	it("is left as its command and first start, and run again under its id with the sleep it has left", async () => {
		const { session, id } = await sleeping();

		expect(leaveEnds(session.events, "s1", [])).toBeTypeOf("function");
		expect(entries(session, CARRIED_ENTRY)).toEqual([
			{
				at: expect.any(Number),
				jobs: [
					{
						id,
						kind: "shell",
						label: LABEL,
						toolCallId: "call-1",
						work: TIMER,
					},
				],
				results: [],
			},
		]);

		// Opened where it landed, a thousand seconds after its first start.
		const landed = activate(logOf(session));
		const ran: string[] = [];
		const takenUp: unknown[] = [];
		landed.events.on(JOBS_TAKEN_UP, (said) => void takenUp.push(said));
		takesUpCarried(landed.events, TIMER_WORK, (work) =>
			takeUpTimer(work, {
				label: () => LABEL,
				session: () => "s1",
				now: () => TIMER.startedAt + 1_000_000,
				run: (command) => {
					ran.push(command);
					return new Promise(() => {});
				},
			}),
		);
		await landed.fire("session_start", { reason: "startup" });

		expect(ran).toEqual([
			'sleep 2420; date -u +%FT%TZ; echo "the hourly count is due"',
		]);
		expect(findJobHost(landed.events)?.running?.()).toEqual([
			{ id, kind: "shell", label: LABEL, again: true },
		]);
		expect(takenUp, "said as a job that only waits").toEqual([
			{
				jobId: id,
				kind: "shell",
				label: LABEL,
				toolCallId: "call-1",
				waits: true,
			},
		]);
		expect(landed.said, "no end is said, so no turn is spent").toEqual([]);
		expect(
			waitsOf(landed.events, "s1"),
			"and it goes on again as it came",
		).toEqual([expect.objectContaining({ job: id, laidAgain: true })]);
	});

	it("is said as stopped where the machine it lands on runs no timer again", async () => {
		const { session } = await sleeping();
		leaveEnds(session.events, "s1", []);

		// A harness from before this, or a record that reads as no timer.
		const landed = activate(logOf(session));
		await landed.fire("session_start", { reason: "startup" });

		expect(findJobHost(landed.events)?.running?.()).toEqual([]);
		expect(landed.said.join("\n"), "so the session is told").toContain(LABEL);
	});
});

describe("a wait a carry to another machine loses nothing of", () => {
	/** A carry handing `work` on, as a kept command's does once it runs. */
	const handing = (work?: CarriedShell) => ({
		carry: { what: () => work, handed: () => {} },
	});
	const KEPT = handing({ ...WORK, keep: "/kept/left", mark: "left" });

	/** What session s1 says of the one job started as `spec`. */
	async function saidOf(spec: JobSpec) {
		const { events, fire } = activate();
		await fire("session_start", { reason: "startup" });
		findJobHost(events)?.start(spec);
		return waitsOf(events, "s1")?.[0];
	}

	it("is a command whose label reads whole as a wait and whose work can be handed on", async () => {
		expect(
			await saidOf({ kind: "shell", label: "sleep 600", ...KEPT }),
		).toMatchObject({ label: "sleep 600", laidAgain: true });
	});

	it("is no command that does more, none whose label is cut short, and no fleet or round", async () => {
		for (const spec of [
			{ kind: "shell", label: "npm test", ...KEPT },
			{ kind: "shell", label: "sleep 600 ...", ...KEPT },
			{ kind: "subagent", label: "sleep 600", ...KEPT },
			{ kind: "review-council", label: "sleep 600", ...KEPT },
		]) {
			const said = await saidOf(spec);
			expect(said, spec.label).toMatchObject({ label: spec.label });
			expect(said, `${spec.kind}: ${spec.label}`).not.toHaveProperty(
				"laidAgain",
			);
		}
	});

	it("is no wait with no work to hand on, which holds a carry until it ends", async () => {
		const specs: [string, JobSpec][] = [
			["no carry", { kind: "shell", label: "sleep 600" }],
			["none yet", { kind: "shell", label: "sleep 600", ...handing() }],
		];
		for (const [why, spec] of specs) {
			const said = await saidOf(spec);
			expect(said).toMatchObject({ label: "sleep 600" });
			expect(said, why).not.toHaveProperty("laidAgain");
		}
	});
});
