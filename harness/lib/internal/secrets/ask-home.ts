/**
 * A secret ask sent home: how a session on a machine with no daemon to
 * ask, such as a cloud room, asks for one of Joel's secrets anyway.
 *
 * The ask is said as a want of the kind `secret-ask`, which crosses to
 * the person's own machine in the session's presence as any want does.
 * The want's whole ask is the body `pi-machine-ask file` reads there
 * (machine-ask.ts): the node on that machine hands it over, and the ask
 * is put to the person marked with this machine's name, as that node
 * names it. The body says the folder on this machine the command runs
 * in and a key made for the one ask, so on the person's yes nothing
 * runs there: the one line that program prints comes back the way an
 * answer in the person's own words does, as a steer to the want, and
 * holds the value sealed to that key (sealed.ts), which the session
 * that asked opens and gives to the command here (given-run.ts). The
 * value crosses only sealed, and never the other way.
 *
 * The want's words pass through the scrub every want does, so a body
 * the scrub would change is refused here, before it is said: a command
 * that names a credential outright has no need of an ask, and one
 * changed on the way would run as something the session never wrote.
 * The body is plain ASCII, every other character escaped, so nothing in
 * it is folded as an unseen character on the way.
 */

import { isRecord } from "../record.ts";
import { GONE, TAKEN } from "../session/took.ts";
import {
	ASKED_CHARS,
	type GivenAnswer,
	HOME_ASK_WANT,
	type Wants,
	wholeAsk,
} from "../session/wants.ts";
import {
	MACHINE_ASK_KIND,
	type MachineAnswer,
	type MachineAsk,
	machineAskOf,
} from "./machine-ask.ts";
import { refusalAtHome } from "./secret-ask.ts";
import { scrubSecrets } from "./secrets.ts";

/**
 * The line a want carrying an ask says to anyone listing wants: the
 * kind alone, since a listing on another machine is read by agents
 * there, and the ask's item, command and why are this machine's text.
 */
export const HOME_ASK_SAID = "A secret ask sent to Joel's own machine";

/**
 * The states an answer from home may say, as the daemon and the filing
 * name them, and `unasked`, which the node at home says when it couldn't
 * start the filing or the filing printed nothing.
 */
const STATES: ReadonlySet<string> = new Set([
	"ran",
	"sealed",
	"refused",
	"expired",
	"failed",
	"stopped",
	"unanswered",
	"unasked",
]);

/**
 * The body a want carries home for `ask`, or why it can't: JSON of the
 * five fields in plain ASCII, within what a want's whole ask may hold,
 * and unchanged by the scrub and the folding a want's words pass
 * through, so what is run at home is what was asked here.
 */
export function homeAskBody(
	ask: MachineAsk,
): { readonly body: string } | { readonly refused: string } {
	// What the daemon at home would refuse is said here, not a crossing later.
	const refused = refusalAtHome(ask);
	if (refused !== undefined) return { refused };
	const body = JSON.stringify({
		kind: MACHINE_ASK_KIND,
		item: ask.item,
		argv: ask.argv,
		why: ask.why,
		given: ask.given,
		minutes: ask.minutes,
		...(ask.tree === undefined ? {} : { tree: ask.tree }),
		...(ask.sealedTo === undefined ? {} : { sealedTo: ask.sealedTo }),
	}).replace(
		/[^\x20-\x7e]/g,
		(mark) => `\\u${mark.charCodeAt(0).toString(16).padStart(4, "0")}`,
	);
	if (body.length > ASKED_CHARS) {
		return {
			refused: `the ask runs to ${body.length} characters as it is sent, past the ${ASKED_CHARS} an ask sent to Joel's own machine may hold; give a shorter command`,
		};
	}
	// Each word is read as it was written as well as in the body, where a
	// line end's escape runs into what follows it and would hide a key.
	const words = [
		ask.item,
		ask.why,
		ask.given,
		ask.tree ?? "",
		...ask.argv,
		body,
	];
	if (words.some((text) => scrubSecrets(text).text !== text)) {
		return {
			refused:
				"the ask's words hold what reads as a credential, which never goes in an ask; name the secret by its item and let the command read it from its variable",
		};
	}
	if (wholeAsk(body, HOME_ASK_SAID) !== body) {
		return { refused: "the ask's words wouldn't reach home as they are" };
	}
	// What home's filing would refuse of the body itself, said here too.
	const read = machineAskOf(body);
	if ("refused" in read) return { refused: read.refused };
	return { body };
}

/**
 * How an ask ended, read from the line that came back, or nothing when
 * the line isn't one: JSON holding a state the daemon or the filing
 * names and a why, with the exit, output, cut and sealed value of their
 * own types where they are there. Anything else in it is left out.
 */
export function homeAnswerOf(line: string): MachineAnswer | undefined {
	let said: unknown;
	try {
		said = JSON.parse(line);
	} catch {
		// Whatever came back, it isn't an answer.
		return undefined;
	}
	if (!isRecord(said)) return undefined;
	const { state, exit, output, cut, sealed, why } = said;
	if (typeof state !== "string" || !STATES.has(state)) return undefined;
	if (typeof why !== "string") return undefined;
	return {
		state,
		...(typeof exit === "number" || exit === null ? { exit } : {}),
		...(typeof output === "string" ? { output } : {}),
		...(typeof cut === "boolean" ? { cut } : {}),
		...(typeof sealed === "string" ? { sealed } : {}),
		why,
	};
}

/** How a wait on an ask sent home ended. */
export type HomeWaited =
	| { readonly kind: "answered"; readonly answer: MachineAnswer }
	| { readonly kind: "garbled" }
	| { readonly kind: "stopped" }
	| { readonly kind: "unanswered" }
	| { readonly kind: "busy" };

/**
 * Says `body` as a secret-ask want on `wants`, and waits for the line
 * that answers it: until one comes, `signal` stops the wait, or
 * `withinMs` passes with none. The want is lowered however the wait
 * ends, which is the sign at home to take the ask back. A line that is
 * no answer ends the wait as garbled rather than being waited past,
 * since the want takes one answer. Where a secret ask already stands
 * the wait ends busy at once and nothing is said, so that ask keeps
 * its want and its answer.
 */
export function askHome(
	body: string,
	wants: Wants,
	signal: AbortSignal,
	withinMs: number,
): Promise<HomeWaited> {
	return new Promise((resolve) => {
		let timer: ReturnType<typeof setTimeout> | undefined;
		let lower: (() => void) | undefined;
		let ended = false;
		const end = (waited: HomeWaited) => {
			if (ended) return;
			ended = true;
			clearTimeout(timer);
			signal.removeEventListener("abort", stopped);
			lower?.();
			resolve(waited);
		};
		const stopped = () => end({ kind: "stopped" });
		if (signal.aborted) {
			end({ kind: "stopped" });
			return;
		}
		// A want of a kind still standing is raised again under the id it
		// has, so an ask already out would lend this one its id, and home's
		// answer to that ask would be read as this one's. The wants outlive
		// a reload, which whatever else guards a second ask may not, so the
		// ask already out keeps its want and this one is not sent.
		if (wants.stands?.(HOME_ASK_WANT) === true) {
			end({ kind: "busy" });
			return;
		}
		signal.addEventListener("abort", stopped, { once: true });
		// Past this nobody at home is answering, so the want is lowered
		// rather than left standing. The timer is the deadline, not a poll.
		timer = setTimeout(() => end({ kind: "unanswered" }), withinMs);
		lower = wants.raise(
			HOME_ASK_WANT,
			HOME_ASK_SAID,
			new Date(),
			{
				// No choice answers it: only the line from home does, taken
				// as an answer in words.
				choices: [],
				allowOther: true,
				take(given: GivenAnswer) {
					if (ended) return GONE;
					const answer =
						"other" in given ? homeAnswerOf(given.other) : undefined;
					end(answer ? { kind: "answered", answer } : { kind: "garbled" });
					return TAKEN;
				},
			},
			body,
		);
		// An answer taken as the want was raised ended the wait before
		// there was anything to lower.
		if (ended) lower();
	});
}
