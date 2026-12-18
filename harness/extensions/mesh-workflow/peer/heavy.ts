/**
 * Leasing what a session's tools change and run: files it edits, checkouts
 * git rewrites, and heavy work, claimed as each call starts.
 */

import {
	isToolCallEventType,
	type ToolCallEventResult,
} from "@earendil-works/pi-coding-agent";
import { sessionCwd } from "../../../lib/core/session/index.ts";
import { whereItRuns } from "../../../lib/internal/priority/send.ts";
import {
	heavyOf,
	toldByConfig,
} from "../../../lib/internal/priority/told-workplace.ts";
import { couldHandOff } from "../../../lib/jobs/hand-off.ts";
import { onJobFinished, onJobTakenUp } from "../../../lib/jobs/host.ts";
import {
	LEASE_EVENT,
	type LeaseEvent,
	leaseEventFrom,
} from "../../../lib/mesh/lease.ts";
import { NOTED } from "../delivery.ts";
import {
	createCallNotes,
	createHeavyCalls,
	takeAskingCalls,
	takeHeavyCalls,
	takeWaitingCalls,
} from "../leases.ts";
import { waitsInPresence } from "./carry-tells.ts";
import { delivered, type MeshState } from "./mesh.ts";
import { barredByOrder, lookOnceFree } from "./order-bars.ts";

/** Claim what this peer's tool calls change and run, over pi's events. */
export function watchHeavyWork(m: MeshState) {
	/** Claim or give up heavy work, saying so when it overlaps another's. */
	const heavy = (event: LeaseEvent) => {
		// A job carried through a reload can end before this runtime has its
		// leases; its release waits for them rather than being lost.
		if (!m.own && "release" in event) {
			m.unowned.push(event);
			return;
		}
		claim(event);
	};
	// The last claim or release, settled once it has reached the board.
	let reached: Promise<void> = Promise.resolve();
	const claim = (event: LeaseEvent) => {
		reached = m.leasing
			.heavy(event)
			.then((said) => {
				if (!said) return;
				m.pi.sendMessage(
					{
						customType: NOTED,
						content: said,
						display: true,
						details: delivered([], []),
					},
					{ triggerTurn: false },
				);
			})
			// The lease only tells other peers; a board that can't be written
			// must not fail the heavy call it announces.
			.catch(() => {});
	};

	// The calls a reload carried over from the runtime before this one.
	for (const [call, job] of takeWaitingCalls()) m.waitingCalls.set(call, job);
	for (const [call, job] of takeAskingCalls()) m.askingCalls.set(call, job);
	// The heavy builders and checkouts as the config last told them: a
	// command carried here is claimed as it is taken up, with no time to
	// ask, so it is read by the lists the last read left. Until the first
	// lands they are as the queue knew them before a config told any.
	let heavyTold = heavyOf({});
	const toldNow = async () => {
		const told = await toldByConfig();
		heavyTold = heavyOf(told);
		return told;
	};
	void toldNow();
	const heavyCalls = createHeavyCalls(
		heavy,
		undefined,
		takeHeavyCalls(),
		m.waitingCalls,
		() => heavyTold,
		m.askingCalls,
	);
	const callNotes = createCallNotes();
	// An ordered carry that stands is looked at as the session's last
	// background command ends (order-bars.ts).
	const freed = lookOnceFree(() => m.ordering, heavyCalls);

	// A change claims its file, and a peer reaching for a file another is
	// changing goes ahead beside them, told who on its result. A git
	// command that rewrites a checkout claims it the same way, and a heavy
	// command claims its kind of work. Never throws: pi blocks a tool
	// whose handler fails.
	m.pi.on(
		"tool_call",
		async (event, called): Promise<ToolCallEventResult | undefined> => {
			try {
				if (isToolCallEventType("bash", event)) {
					// A new background command would hold a session whose
					// ordered carry stands: it runs nothing and is told why.
					// One that would run in place is no background command.
					const barred =
						m.pi.events &&
						couldHandOff(event.toolCallId, called?.mode, m.pi.events)
							? barredByOrder(
									m.ordering?.stands(),
									m.peer?.session,
									event.input,
								)
							: undefined;
					if (barred !== undefined) return { block: true, reason: barred };
					const cwd = sessionCwd(called);
					// The command as it will run: a VM check bound for the
					// builder is no VM work here to lease (send.ts).
					const written = event.input.command;
					const command =
						typeof written === "string"
							? ((await whereItRuns(
									event.toolCallId,
									written,
									cwd,
									called?.signal,
								)) ?? written)
							: written;
					if (typeof command === "string") {
						const stopped = callNotes.met(
							event.toolCallId,
							await m.leasing.rewrite(command, cwd),
						);
						if (stopped) return stopped;
					}
					if (m.own && m.peer) {
						// A timed run and a place's own builder are known by what
						// this machine's config tells, read for each command.
						heavyCalls.called(
							event.toolCallId,
							command,
							typeof command === "string" ? await toldNow() : {},
						);
					}
					return undefined;
				}
				const path =
					isToolCallEventType("edit", event) ||
					isToolCallEventType("write", event)
						? event.input.path
						: undefined;
				if (typeof path !== "string" || path === "") return undefined;
				callNotes.met(
					event.toolCallId,
					await m.leasing.reach(path, sessionCwd(called)),
				);
				return undefined;
			} catch {
				return undefined;
			}
		},
	);

	m.pi.on("tool_result", async (event) => {
		heavyCalls.answered(event.toolCallId, event.content);
		// Judged a wait, its job's wait may now say a carry loses nothing.
		if (m.peer && m.waitingCalls.has(event.toolCallId)) {
			waitsInPresence(m, m.peer);
		}
		const content = callNotes.noted(event.toolCallId, event.content);
		return content ? { content } : undefined;
	});
	// A call another handler refused ends with no tool_result.
	m.pi.on("tool_execution_end", async (event) => {
		heavyCalls.closed(event.toolCallId);
		callNotes.closed(event.toolCallId);
		m.stuck.callEnded();
	});
	if (m.pi.events) {
		onJobFinished(m.pi.events, ({ toolCallId }) => {
			if (toolCallId === undefined) return;
			// One taken up and ended before the leases came claims nothing.
			const waiting = m.takenUnowned.findIndex(([id]) => id === toolCallId);
			if (waiting >= 0) m.takenUnowned.splice(waiting, 1);
			const held = heavyCalls.held().length;
			heavyCalls.finished(toolCallId);
			// Its last call that held heavy work gave it up: looked at once
			// that has reached the board, where a look reads what it holds.
			// Only here, as a background command ends: a look counts as a
			// tick of an order's rests, which a run's own calls would spend.
			if (held > 0 && heavyCalls.held().length === 0) void reached.then(freed);
		});
		// A bash call carried here through a host's restart or a move claims
		// its heavy work again, so its end above lets it go: the session it
		// left let go of everything as it ended. Its label is its command's
		// first line, which names its kind of work as the command did, and
		// one running none still claims its background job. One taken up
		// as work any machine takes up only waits, whatever a label cut
		// short reads as, so it claims nothing and a carry reads it as a
		// wait.
		onJobTakenUp(m.pi.events, ({ toolCallId, jobId, kind, label, waits }) => {
			if (toolCallId === undefined || kind !== "shell") return;
			if (waits === true) {
				m.waitingCalls.set(toolCallId, jobId);
				return;
			}
			if (m.own && m.peer) heavyCalls.takenUp(toolCallId, jobId, label);
			else m.takenUnowned.push([toolCallId, jobId, label]);
		});
	}

	// Heavy work is claimed by whatever places it, over pi's bus.
	m.pi.events?.on(LEASE_EVENT, (data: unknown) => {
		const event = leaseEventFrom(data);
		if (event) heavy(event);
	});

	return { heavy, claim, heavyCalls, callNotes };
}

/** What watchHeavyWork gives the modules after it. */
export type HeavyWork = ReturnType<typeof watchHeavyWork>;
