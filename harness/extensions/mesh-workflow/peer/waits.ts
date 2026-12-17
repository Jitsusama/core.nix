/**
 * The holds a peer waits on and what it raised for the person: asked about
 * on a clock while any stands, and told once settled.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { sessionKeyOf } from "../../../lib/core/session/identity.ts";
import { sandboxFor } from "../../../lib/internal/sandbox/sandbox.ts";
import { unlaidTold, unlaidToTell } from "../../../lib/mesh/waiting-laid.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { NOTED } from "../delivery.ts";
import { yesAwaitedOn } from "../tools/end-typed.ts";
import { settledText } from "../wait.ts";
import type { MeshState } from "./mesh.ts";
import { type RunsCheck, rememberedGuard, sessionCheck } from "./own-checks.ts";

/** What the clocks over this peer's waits read and set. */
export type WaitsOn = Pick<
	MeshState,
	"settleWatch" | "waitClock" | "settleClock" | "turnAsked" | "waitCheckMs"
> &
	Partial<Pick<MeshState, "waiting" | "env">> & {
		readonly pi: Pick<ExtensionAPI, "sendMessage">;
		readonly ctx:
			| (Pick<ExtensionContext, "isIdle"> &
					Partial<Pick<ExtensionContext, "cwd" | "sessionManager" | "hasUI">>)
			| undefined;
		readonly pausing: { readonly paused: boolean };
		readonly leasing: Pick<MeshState["leasing"], "lapsed">;
		readonly own: Pick<NonNullable<MeshState["own"]>, "leases"> | undefined;
		readonly resumes:
			| Pick<NonNullable<MeshState["resumes"]>, "add">
			| undefined;
	};

/**
 * Hand the session `content` as a note of the mesh's: a turn of its
 * own when `idle`, unless one was asked already or its person holds
 * it, and after the run under way if not.
 */
export function noteToSession(
	m: Pick<WaitsOn, "pi" | "turnAsked" | "pausing">,
	content: string,
	idle: boolean,
): void {
	const message = { customType: NOTED, content, display: true };
	if (!idle) {
		m.pi.sendMessage(message, { deliverAs: "followUp" });
		return;
	}
	const turn = !m.turnAsked && !m.pausing.paused;
	if (turn) m.turnAsked = true;
	m.pi.sendMessage(message, { triggerTurn: turn });
}

/** The clocks over what this peer waits on. */
export function createWaits(m: WaitsOn) {
	/** Whether the holds waited on still stand, asked while any is. */
	const checkWaits = async () => {
		const ends = await m.leasing.lapsed().catch(() => []);
		for (const end of ends) m.resumes?.add(end);
		if (!m.own?.leases.some((lease) => lease.kind === "wait")) {
			clearInterval(m.waitClock);
			m.waitClock = undefined;
		}
	};
	/**
	 * Tell this session what it raised for the person has settled: a
	 * turn of its own when idle, since a run that ended Blocked on him
	 * has nothing else to wake it, and after the run under way if not.
	 * It reads off the thread: a host ticks it each minute for every
	 * conversation that raised something.
	 */
	const tellSettled = async () => {
		const watch = m.settleWatch;
		const clock = m.settleClock;
		if (!watch || !clock || !m.ctx) return;
		let gone: Awaited<ReturnType<typeof watch.settledOff>>;
		let idle: boolean;
		try {
			gone = await watch.settledOff();
			// The session went while it read: shutdown clears the clock, and a
			// new start replaces it.
			if (m.settleClock !== clock || !m.ctx) return;
			idle = m.ctx.isIdle?.() ?? false;
		} catch {
			// A file being replaced or a stale context: the next tick looks again.
			return;
		}
		if (!watch.watching()) {
			clearInterval(m.settleClock);
			m.settleClock = undefined;
		}
		if (gone.length > 0) noteToSession(m, settledText(gone), idle);
	};
	/**
	 * Tell this session, once, of the row for the person's say it wrote
	 * that stands unmarked two minutes on, the word `laid` not come for
	 * it (lib/mesh/waiting-laid.ts): a turn of its own when idle, since
	 * nothing else wakes a session at rest on a row nothing confirms,
	 * and after the run under way if not. It rings nothing, and nothing ends.
	 */
	const tellUnlaid = async (now = Date.now()) => {
		const { waiting, ctx } = m;
		if (!waiting || !ctx) return;
		let row: Awaited<ReturnType<typeof unlaidToTell>>;
		try {
			const far = workerSocket(m.env) !== undefined;
			row = await unlaidToTell(waiting, far, now);
		} catch {
			// A file being replaced or a lock not had: the next tick looks again.
			return;
		}
		if (row === undefined || !m.ctx) return;
		const message = {
			customType: NOTED,
			// The run this begins tells them, so their yes is awaited from its end.
			content: unlaidTold(row.id, yesAwaitedOn(m.ctx)),
			display: true,
		};
		if (!(m.ctx.isIdle?.() ?? false)) {
			m.pi.sendMessage(message, { deliverAs: "followUp" });
			return;
		}
		const turn = !m.turnAsked && !m.pausing.paused;
		if (turn) m.turnAsked = true;
		m.pi.sendMessage(message, { triggerTurn: turn });
	};
	// The fence its commands run in, drawn once, when a check first runs.
	let drawn: ReturnType<typeof sandboxFor> | undefined;
	const fence = () => {
		drawn ??= sandboxFor();
		return drawn;
	};
	// The ssh guard its commands run under, each read after the last.
	const guard = rememberedGuard();
	/** A check nothing else judges, run where this session's commands run. */
	const runs: RunsCheck = async (check, ending) => {
		const { cwd, sessionManager } = m.ctx ?? {};
		if (!cwd || !sessionManager) return false;
		const session = sessionKeyOf({ sessionManager });
		return sessionCheck({ session, cwd }, fence, { guard })(check, ending);
	};
	/**
	 * Judge its own checks as it starts and as a run of it ends
	 * (own-checks.ts), and tell it at once of what one settled.
	 */
	const judgeOwn = async () => {
		if (await m.settleWatch?.own?.look(runs)) await tellSettled();
	};
	/** A tick of the settle clock: its own checks if due, then the telling. */
	const tickSettled = async () => {
		await m.settleWatch?.own?.tick(runs);
		await tellSettled();
		await tellUnlaid();
	};
	const watchSettled = () => {
		if (m.settleClock || !m.settleWatch?.watching()) return;
		m.settleClock = setInterval(() => void tickSettled(), m.waitCheckMs);
		m.settleClock.unref?.();
	};

	const watchWaits = () => {
		if (m.waitClock || !m.own?.leases.some((lease) => lease.kind === "wait")) {
			return;
		}
		m.waitClock = setInterval(() => void checkWaits(), m.waitCheckMs);
		m.waitClock.unref?.();
	};

	return {
		checkWaits,
		judgeOwn,
		tellSettled,
		tellUnlaid,
		watchSettled,
		watchWaits,
	};
}

/** What createWaits gives the modules after it. */
export type Waits = ReturnType<typeof createWaits>;
