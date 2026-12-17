/**
 * The lines of a session log the idle-cell count's tests feed it, each
 * as pi and the harness write it, and the count of a log made of them.
 */

import { LogCount, type LogDay } from "../../scripts/idle-cells-log.ts";

/** The day every test counts. */
export const DAY = "2026-11-12";
/** Noon on the day after, so the whole day is counted. */
export const NOW = Date.parse("2026-11-13T12:00:00.000Z");
export const HOUR_MS = 3_600_000;

let sequence = 0;

/** `HH:MM:SS` on the counted day, as an ISO time. */
export function on(clock: string, day = DAY): string {
	return `${day}T${clock}.000Z`;
}

/** A model call that ended at `clock`, having taken a second. */
export function call(
	clock: string,
	opts: {
		stop?: string;
		read?: number;
		write?: number;
		cost?: number;
		tools?: readonly { name: string; command?: string; action?: string }[];
		id?: string;
		day?: string;
	} = {},
): string {
	sequence += 1;
	const ended = Date.parse(on(clock, opts.day));
	const tools = opts.tools ?? [];
	const write = opts.write ?? 0;
	return JSON.stringify({
		type: "message",
		id: opts.id ?? `a${sequence}`,
		timestamp: new Date(ended).toISOString(),
		message: {
			role: "assistant",
			content: tools.map((tool) => ({
				type: "toolCall",
				name: tool.name,
				arguments: {
					...(tool.command === undefined ? {} : { command: tool.command }),
					...(tool.action === undefined ? {} : { action: tool.action }),
				},
			})),
			usage: {
				input: 2,
				cacheRead: opts.read ?? 100_000,
				cacheWrite: write,
				cost: { total: opts.cost ?? 0.1, cacheWrite: write / 100_000 },
			},
			stopReason: opts.stop ?? (tools.length > 0 ? "toolUse" : "stop"),
			timestamp: ended - 1000,
		},
	});
}

/** A user message at `clock`. */
export function said(clock: string, text: string): string {
	return JSON.stringify({
		type: "message",
		timestamp: on(clock),
		message: { role: "user", content: [{ type: "text", text }] },
	});
}

/** A background job's report, as the harness opens one. */
export const JOB =
	"[Automated message, no human input: background work is reporting.]\n\n[j1] sleep 270";

/** A mesh message put in the conversation at `clock`. */
export function mesh(clock: string, head: string): string {
	return JSON.stringify({
		type: "custom_message",
		customType: "mesh",
		content: `Mesh message [0a1b2c3d] ${head}:\n\nwords`,
		timestamp: on(clock),
	});
}

/**
 * A delivery as the mesh writes it in a log, copied from one of
 * 16 December with its words cut: every message that waited, each with
 * its intent, whom it went to and what it answers, and whether the
 * delivery began a turn. Each says it was sent at its own `sent`, else
 * at the delivery's, else half a second before it reached the log, and
 * each is kept with the mesh's reason for it: its own `why`, else that
 * it answers the cell's question where it answers anything, else that
 * it was sent to the cell.
 */
export function delivered(
	clock: string,
	messages: readonly {
		intent: string;
		to: readonly string[];
		re?: string;
		sent?: string;
		why?: string;
	}[],
	turn = true,
	sent?: string,
): string {
	const at = Date.parse(on(clock));
	const stamped = sent === undefined ? at - 500 : Date.parse(on(sent));
	return JSON.stringify({
		type: "custom_message",
		customType: "mesh",
		content: messages
			.map(
				(one) =>
					`Mesh message [f937e8c3] (${one.intent}) from HARBOR to ${one.to.join(", ")} at 2026-11-11 22:10:\n\nwords`,
			)
			.join("\n\n"),
		display: true,
		details: {
			messages: messages.map((one) => ({
				v: 1,
				id: "1797402735894-HARBOR-1-f937e8c3",
				at: new Date(
					one.sent === undefined ? stamped : Date.parse(on(one.sent)),
				).toISOString(),
				from: "HARBOR",
				to: one.to,
				intent: one.intent,
				text: "words",
				pid: 4153135,
				...(one.re === undefined ? {} : { re: one.re }),
			})),
			glanced: [],
			at,
			turn,
			why: messages.map(
				(one) =>
					one.why ??
					(one.re === undefined
						? "sent to this peer"
						: "answering this peer's question"),
			),
			forThisPeer: true,
		},
		id: "0ad05b70",
		parentId: "675cbf17",
		timestamp: on(clock),
	});
}

/** What a session says as it starts again after a park of `restedMs`. */
export function parkWoke(clock: string, restedMs: number): string {
	return JSON.stringify({
		type: "custom_message",
		customType: "park-woke",
		content: "This session was parked",
		details: { restedMs, wokeAt: on(clock) },
		timestamp: on(clock),
	});
}

/** Count `lines` as one log's day. */
export function counted(lines: readonly string[], seen?: Set<string>): LogDay {
	const count = new LogCount(DAY, seen);
	for (const line of lines) count.feed(line);
	return count.done(NOW);
}
