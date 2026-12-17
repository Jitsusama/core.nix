/**
 * Opening each run of the sessions a switch names with the standing
 * note on writing to their person (lib/prose/reply-note.ts says what
 * the note is and why it is a message): the wiring, and the switch.
 *
 * Off unless `~/.local/state/pi/agentic-harness.pi/convention-context/reply-note`
 * names the session on a line, by its id or as `all`, followed by the
 * reader's name, since the note speaks of them by name and this
 * package names nobody:
 *
 *   all Ada
 *
 * Read when each run starts, so one session can try it before the
 * rest and a change needs no restart. A session named by its id keeps
 * its line across a rollover, whose fresh log has another id: the ids
 * it had are carried in the roll's record.
 *
 * A terminal session and a hosted conversation are given it, whoever
 * started them; a subagent and a print run write to no person. A run
 * a host carries on (after a restart, or for words left queued when
 * the carried run settled) is passed over: pi holds such a run's
 * message for the prompt after it, which would then be given two.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	noteSwitch,
	REPLY_NOTE_TYPE,
	replyNote,
} from "../../lib/prose/reply-note.ts";
import {
	READ_MODES,
	type SessionIds,
	switchFile,
	switchText,
} from "./switched.ts";

/** What the switch is called. */
const SWITCH = "reply-note";

/** The switch naming the sessions given the note, and their reader. */
export function replyNoteSwitch(): string {
	return switchFile(SWITCH);
}

/** What starts a run that a host carries on. */
const CARRIED_ON = "continue";

/** Open each run of a switched session with the reply note. */
export function registerReplyNote(pi: ExtensionAPI, ids: SessionIds): void {
	const warned = new Set<string>();

	pi.on("before_agent_start", (event, ctx) => {
		const known = ids(ctx);
		const trigger: string = event.messageType;
		if (trigger === CARRIED_ON || !READ_MODES.has(ctx.mode)) return undefined;
		const { reader, unread } = noteSwitch(switchText(SWITCH), known);
		if (unread !== undefined && !warned.has(unread) && ctx.hasUI) {
			warned.add(unread);

			ctx.ui.notify(
				`The reply note's switch has a line for this session that names no reader, so it was passed over: ${unread}`,
				"warning",
			);
		}
		if (reader === undefined) return undefined;
		return {
			message: {
				customType: REPLY_NOTE_TYPE,
				content: replyNote(reader),
				display: false,
			},
		};
	});
}
