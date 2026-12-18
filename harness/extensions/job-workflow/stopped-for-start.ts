/**
 * A session's commands, stopped for a start asked from outside.
 *
 * A room's pi is the second process of a pid space of its own, which
 * ends with it, so a command a seat has out dies at its quit and holds
 * every start. For a harness laid the seat waits the command out. For
 * a start a cell or the person asked for
 * (lib/internal/reload/begin-again.ts) it asks here, just ahead of its
 * quit (restart-carries.ts, `stopForStart`): on 17 December eighteen
 * sessions were each asked to stop their timers and watchers by hand
 * first, and nine then had no turn for forty minutes in which to lay
 * them again.
 *
 * Each command still under way is stopped as the agent's own stop
 * stops one, so nothing is said of its end and no record of it is left
 * for the start to take up, and is answered with its command whole, as
 * its bash call in the session's log has it: a job's label keeps one
 * line of it, cut short. The seat writes what was stopped in the log,
 * and the pi that starts tells its session, once.
 */

import { isRecord } from "../../lib/internal/record.ts";
import { scrubSecrets } from "../../lib/internal/secrets/secrets.ts";
import {
	COMMAND_KIND,
	type StoppedCall,
} from "../../lib/internal/session/restart-carries.ts";
import type { Jobs } from "./jobs.ts";

/**
 * The command the bash call `toolCallId` was made with, as `entries`
 * hold it, newest first, or nothing where they hold no such call.
 */
function commandOf(
	entries: readonly unknown[],
	toolCallId: string,
): string | undefined {
	for (let at = entries.length - 1; at >= 0; at--) {
		const entry = entries[at];
		if (!isRecord(entry) || !isRecord(entry.message)) continue;
		const { content } = entry.message;
		if (!Array.isArray(content)) continue;
		for (const part of content) {
			if (
				isRecord(part) &&
				part.type === "toolCall" &&
				part.id === toolCallId &&
				isRecord(part.arguments) &&
				typeof part.arguments.command === "string"
			) {
				return part.arguments.command;
			}
		}
	}
	return undefined;
}

/**
 * Stop each command among `jobs` still under way and answer what each
 * was, oldest first; `entries` reads the session's log, once and only
 * where a command is out.
 */
export function stopCommands(
	jobs: Jobs,
	entries: () => readonly unknown[],
): StoppedCall[] {
	const out = jobs
		.list()
		.filter(
			({ spec, state }) => state === "running" && spec.kind === COMMAND_KIND,
		);
	if (out.length === 0) return [];
	const log = entries();
	const stopped: StoppedCall[] = [];
	for (const { id, spec, startedAt } of out) {
		const whole =
			spec.toolCallId === undefined
				? undefined
				: commandOf(log, spec.toolCallId);
		if (jobs.stopForAgent(id) !== "stopped") continue;
		stopped.push({
			id,
			command: whole === undefined ? spec.label : scrubSecrets(whole).text,
			since: new Date(startedAt).toISOString(),
		});
	}
	return stopped;
}
