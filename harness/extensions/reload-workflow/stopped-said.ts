/**
 * What a session is told of the commands its seat stopped to begin
 * again where a cell or the person asked it to (room.ts stops them,
 * restart-carries.ts says how).
 *
 * A session asked from outside is in no turn as it goes, and a start
 * gives it none: of eighteen sessions that stopped their own timers
 * and watchers for such a start on 17 December, nine had no turn for
 * forty minutes after, and one hourly check was dark for 37. So the
 * pi that start makes says what was stopped, once and as a turn, and
 * the session lays again what it still needs. Where nothing was
 * stopped it says nothing: a turn on a cold cache costs dollars.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { isRecord } from "../../lib/internal/record.ts";
import type { StoppedCall } from "../../lib/internal/session/restart-carries.ts";
import { RESTARTING_ENTRY } from "./start-over.ts";
import { sayAsATurn } from "./tree-start.ts";

/** The entry a pi writes once it has said what a start stopped. */
const SAID_ENTRY = "reload-stopped-said";

/** What the job that says it is called. */
const LABEL = "the start asked of this session";

/** What a start stopped, and for whom, as its entry in the log has it. */
interface Stopped {
	readonly stopped: readonly StoppedCall[];
	readonly askedBy: readonly string[];
}

function isStoppedCall(value: unknown): value is StoppedCall {
	return (
		isRecord(value) &&
		typeof value.id === "string" &&
		typeof value.command === "string" &&
		typeof value.since === "string"
	);
}

/**
 * What a start `branch` holds stopped, where no pi has said it yet:
 * the newest that stopped something, read back as far as the last
 * saying, so one whose pi ended before it spoke is said by the next.
 * An entry that says the seat stayed is no start, and was said as it
 * stayed.
 */
export function stoppedUnsaid(branch: readonly unknown[]): Stopped | undefined {
	for (let at = branch.length - 1; at >= 0; at--) {
		const entry = branch.at(at);
		if (!isRecord(entry) || entry.type !== "custom") continue;
		if (entry.customType === SAID_ENTRY) return undefined;
		if (entry.customType !== RESTARTING_ENTRY) continue;
		const { data } = entry;
		if (!isRecord(data) || data.stayed === true) continue;
		const stopped = Array.isArray(data.stopped)
			? data.stopped.filter(isStoppedCall)
			: [];
		if (stopped.length === 0) continue;
		const askedBy = Array.isArray(data.askedBy)
			? data.askedBy.filter((by): by is string => typeof by === "string")
			: [];
		return { stopped, askedBy };
	}
	return undefined;
}

/** `names` as one phrase: "a", "a and b", "a, b and c". */
function listed(names: readonly string[]): string {
	return names.length < 2
		? (names[0] ?? "")
		: `${names.slice(0, -1).join(", ")} and ${names.at(-1) ?? ""}`;
}

/**
 * What a session is told of the commands `stopped` for a start that
 * `askedBy` asked for: by the pi that start made, or, where `stayed`,
 * by the pi whose quit didn't hold.
 */
export function stoppedSaid(
	askedBy: readonly string[],
	stopped: readonly StoppedCall[],
	stayed = false,
): string {
	const who = askedBy.length === 0 ? "another session" : listed(askedBy);
	const several = stopped.length > 1;
	const what = several
		? `${stopped.length} background commands`
		: "one background command";
	const calls = stopped.map(
		({ id, command, since }) => `${id}, begun at ${since}:\n${command}`,
	);
	return [
		stayed
			? `This session stopped ${what} of its own to begin again on its own conversation, as ${who} asked, and its quit did not hold: it is up as it was, on the code it ran, and tries again by itself.`
			: `This session was begun again on its own conversation, as ${who} asked. No start carries a background command, so the session stopped ${what} of its own to go; nothing else of it was lost, and its temporary folder is as it was.`,
		`${several ? "They are" : "It is"} not running, and nothing says ${several ? "their ends" : "its end"}:`,
		...calls,
		"Lay again each you still need, a timer for what it had left by when it was begun; do nothing for one you no longer need. Then carry on from where you were.",
	].join("\n\n");
}

/**
 * As a pi starts: say what the start that made it stopped, once and
 * as a turn, where it stopped something. Nothing here may throw.
 */
export function sayStopped(pi: ExtensionAPI, ctx: ExtensionContext): void {
	try {
		const unsaid = stoppedUnsaid(ctx.sessionManager.getBranch());
		if (unsaid === undefined) return;
		pi.appendEntry(SAID_ENTRY, { at: new Date().toISOString() });
		sayAsATurn(pi, stoppedSaid(unsaid.askedBy, unsaid.stopped), LABEL);
	} catch {
		// A context with no session behind it has no start to speak of.
	}
}

/**
 * Say, through `say`, what a seat whose quit didn't hold `stopped` to
 * go, and write that it is said, so no later start says it again.
 */
export function sayStoppedAndStayed(
	pi: Pick<ExtensionAPI, "appendEntry">,
	say: (text: string) => void,
	askedBy: readonly string[],
	stopped: readonly StoppedCall[],
): void {
	if (stopped.length === 0) return;
	pi.appendEntry(SAID_ENTRY, { at: new Date().toISOString() });
	say(stoppedSaid(askedBy, stopped, true));
}
