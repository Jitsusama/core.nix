/**
 * An ask for a secret from a session on another machine, filed on this
 * one, where Joel and his password manager are.
 *
 * A session on a machine with no daemon to ask sends what it would have
 * asked (the item, the command as words, why, the variable and how long)
 * to the machine that has one. There it is filed as any ask is, marked
 * with the machine it came from, so Joel's line says so first and the
 * daemon runs the command in an empty folder kept from this machine's
 * home. Only how it ended and its output go back, the value masked
 * wherever the output holds it as it is; a command that prints it
 * changed is Joel's to refuse on the line, as a local ask's is.
 *
 * Such an ask is held to what an ask made on this machine is held to
 * (Joel, 10 December: a session on a cloud room is given what one on
 * his own machine is), so its command may run any program the daemon
 * runs for a local ask, and Joel's line is where it is judged. Its
 * body is read as a stranger's all the same, so it holds its kind and
 * the five fields and no other. No word of it holds a character that
 * isn't shown as it is, which is asked of every ask where it is filed
 * (`putAsk`). And who asked is said only as an address, its quest's
 * title as one short line.
 *
 * An ask that names a folder and a key runs its command on the
 * machine it came from, in that folder (the person, 17 December 2026:
 * a cloud machine's cell is given what one at home is). It is filed
 * saying so, the machine as this machine's node names it and never as
 * the body does, and on the person's yes the daemon runs nothing here:
 * what goes back is the value sealed to that key (sealed.ts), which
 * only the session that asked can open.
 *
 * A machine has one ask waiting at a time, and none for an item and
 * command Joel said no to from it within the hour: the bounds a session
 * holds itself to, kept here as well since nothing on the other machine
 * can be relied on to keep them (machine-ask-bounds.ts).
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { isRecord } from "../record.ts";
import {
	type Bounded,
	fileWithinBounds,
	keepNo,
	whatAsked,
} from "./machine-ask-bounds.ts";
import {
	answerOf,
	asksAnswered,
	isHisNo,
	isSealedTo,
	LONGEST_MINUTES,
	namesAMachine,
	putAsk,
	type SecretAnswer,
	takeAsk,
	titleSaid,
} from "./secret-ask.ts";
import { waitForAnswer } from "./secret-wait.ts";

/** The kind a want carrying an ask says it is. */
export const MACHINE_ASK_KIND = "secret-ask";

/** How long an ask waits on Joel before the daemon ends it. */
const WAITS_MS = 10 * 60 * 1000;

/** Past the ask's wait and its run, how long before nobody is taken to be answering. */
const GRACE_MS = 60 * 1000;

/** The fields an ask's body holds, and the only ones it may. */
const ASK_FIELDS: ReadonlySet<string> = new Set([
	"kind",
	"item",
	"argv",
	"why",
	"given",
	"minutes",
	"tree",
	"sealedTo",
]);

/** What an ask's body is refused for where it holds a field no ask has. */
export const FIELD_NO_ASK_HAS = "the ask holds a field no ask has";

/** What a session on another machine asks for. */
export interface MachineAsk {
	/** The 1Password reference, `op://<vault>/<item>/<field>`. */
	readonly item: string;
	/** The command, as words. */
	readonly argv: readonly string[];
	/** Why, in one line. */
	readonly why: string;
	/** The variable the value goes in. */
	readonly given: string;
	/** How long it may run, in minutes. */
	readonly minutes: number;
	/** The folder it runs in on the machine that asked, with `sealedTo`. */
	readonly tree?: string;
	/** The key its value is sealed to, where its command runs there. */
	readonly sealedTo?: string;
}

/** How an ask from another machine ended, as that machine is told. */
export interface MachineAnswer {
	/** ran, sealed, refused, expired, failed, stopped, unanswered, or another the daemon names. */
	readonly state: string;
	/** The command's exit code; null when it was stopped at its limit. */
	readonly exit?: number | null;
	/** What the command printed, masked and capped by the daemon. */
	readonly output?: string;
	/** Whether the output was cut at its cap. */
	readonly cut?: boolean;
	/** The value sealed to the ask's key, where its state is `sealed`. */
	readonly sealed?: string;
	/** Why it ended as it did, or nothing when it ran to its end. */
	readonly why: string;
}

/** How the why of an ask refused here, before Joel saw a line, opens. */
export const REFUSED_UNSEEN = "refused before it reached Joel: ";

/** An ask refused here, before it reached Joel, and why. */
function refused(why: string): MachineAnswer {
	return { state: "refused", why: `${REFUSED_UNSEEN}${why}` };
}

/**
 * The ask a want's body says, or why it isn't one: JSON of the kind
 * `secret-ask` holding the five fields and no other, each of its own
 * type, but a folder and a key, which go together or not at all. What
 * the daemon holds an
 * ask to (the reference's form, the variable's name, the minutes) is
 * `putAsk`'s to refuse, as it is a local ask's.
 */
export function machineAskOf(
	body: string,
): MachineAsk | { readonly refused: string } {
	let said: unknown;
	try {
		said = JSON.parse(body);
	} catch {
		// Whatever it is, it isn't an ask.
		return { refused: "the ask isn't JSON" };
	}
	if (!isRecord(said) || said.kind !== MACHINE_ASK_KIND) {
		return { refused: `the ask isn't of kind ${MACHINE_ASK_KIND}` };
	}
	if (Object.keys(said).some((field) => !ASK_FIELDS.has(field))) {
		return { refused: FIELD_NO_ASK_HAS };
	}
	const { item, argv, why, given, minutes, tree, sealedTo } = said;
	if (typeof item !== "string") return { refused: "the ask names no item" };
	if (
		!Array.isArray(argv) ||
		argv.length === 0 ||
		!argv.every((word): word is string => typeof word === "string")
	) {
		return { refused: "the ask's command isn't a list of words" };
	}
	if (typeof why !== "string") return { refused: "the ask says no why" };
	if (typeof given !== "string") {
		return { refused: "the ask names no variable" };
	}
	if (typeof minutes !== "number") {
		return { refused: "the ask says no minutes" };
	}
	if (tree === undefined && sealedTo === undefined) {
		return { item, argv, why, given, minutes };
	}
	if (sealedTo === undefined) {
		return {
			refused: "the ask names a folder and no key to seal its value to",
		};
	}
	if (tree === undefined) {
		return { refused: "the ask names a key and no folder to run in" };
	}
	if (typeof tree !== "string") {
		return { refused: "the ask's folder isn't a path" };
	}
	if (typeof sealedTo !== "string" || !isSealedTo(sealedTo)) {
		return { refused: "the ask's key isn't one a value is sealed to" };
	}
	return { item, argv, why, given, minutes, tree, sealedTo };
}

/**
 * Who asked, as the line may say it: a mesh address, or `a session`
 * where what the other machine sent isn't one, so no words of its
 * choosing follow the machine's name.
 */
export function askerSaid(session: string | undefined): string {
	return session !== undefined && /^[A-Za-z0-9#/-]{1,40}$/.test(session)
		? session
		: "a session";
}

/** Where an ask from another machine is filed, and by whom it's said to be. */
export interface Filing {
	/** The machine it came from, as this machine's node knows it. */
	readonly machine: string;
	/** The session's address there, as that machine sent it. */
	readonly session?: string;
	/** The session's quest, as that machine sent it. */
	readonly quest?: { readonly id: string; readonly title: string };
	/** This account's runtime folder, where the asks are. */
	readonly runtimeDir: string | undefined;
	/** Stops the wait and takes the ask back. */
	readonly signal: AbortSignal;
	/**
	 * Told once the item is known to have been released to the command:
	 * when it ran, however it ended, and when the wait was stopped with
	 * its command already running.
	 */
	readonly released?: () => void;
	/** How long the daemon waits on Joel, where a test says another. */
	readonly waitsMs?: number;
	/** The clock the bounds are kept by, where a test says another. */
	readonly now?: () => number;
	/**
	 * Told what went wrong beside the answer, for this machine's own
	 * record: nothing of it goes to the other machine.
	 */
	readonly says?: (line: string) => void;
}

/**
 * Files the ask a want's body says, for the machine it came from, waits
 * on its answer and says how it ended. Nothing is filed, and Joel sees
 * nothing, where the body is no ask, the machine isn't named as a host
 * is, nothing answers asks here, the machine already has an ask waiting, or Joel said no to
 * the same item and command from it within the hour
 * (machine-ask-bounds.ts); each says why. The ask is taken back when the wait ends,
 * however it ends. A wait stopped once Joel had said yes says so, and
 * says the answer where the command had already ended, since by then
 * the item was released whatever the caller went on to do.
 */
export async function fileMachineAsk(
	body: string,
	at: Filing,
): Promise<MachineAnswer> {
	if (!namesAMachine(at.machine)) {
		return refused("the machine it's from isn't named as a host is");
	}
	const ask = machineAskOf(body);
	if ("refused" in ask) return refused(ask.refused);
	const runtime = at.runtimeDir;
	if (!(runtime && asksAnswered(runtime))) {
		return refused("nothing answers asks on the machine it was sent to");
	}
	const folder = join(runtime, "secret-asks");
	const title = at.quest ? titleSaid(at.quest.title) : undefined;
	const bounded: Bounded = {
		runtime,
		machine: at.machine,
		now: at.now ?? Date.now,
	};
	const what = whatAsked(ask.item, ask.argv);
	const waits = at.waitsMs ?? WAITS_MS;
	let id: string;
	try {
		const put = await fileWithinBounds(
			bounded,
			folder,
			what,
			waits + LONGEST_MINUTES * 60 * 1000 + GRACE_MS,
			() =>
				putAsk(
					folder,
					{
						session: askerSaid(at.session),
						...(at.quest && title
							? { quest: { id: askerSaid(at.quest.id), title } }
							: {}),
						item: ask.item,
						why: ask.why,
						argv: ask.argv,
						given: ask.given,
						minutes: ask.minutes,
						// The machine is this node's word for where the want
						// came by, never the body's, which a session writes.
						from: at.machine,
						...(ask.tree === undefined || ask.sealedTo === undefined
							? {}
							: { tree: ask.tree, sealedTo: ask.sealedTo }),
					},
					bounded.now,
				).id,
		);
		if ("refused" in put) return refused(put.refused);
		id = put.filed;
	} catch (error) {
		return refused(error instanceof Error ? error.message : String(error));
	}
	// Whether the ask is left where it lies, answered, once this ends.
	let left = false;
	try {
		const waited = await waitForAnswer(
			folder,
			id,
			at.signal,
			waits + ask.minutes * 60 * 1000 + GRACE_MS,
		);
		if (waited.kind === "unanswered") {
			return {
				state: "unanswered",
				why: "nobody answered the ask, so it was taken back",
			};
		}
		// Stopped with its answer written, it ended as the answer says.
		const answer =
			waited.kind === "answered" ? waited.answer : answerOf(folder, id);
		if (answer) {
			// Sealed for its own machine, the item is released as surely
			// as to a command that ran here.
			if (answer.state === "ran" || answer.state === "sealed") at.released?.();
			// Kept before the ask is taken back, so no re-ask finds neither.
			// One that couldn't be kept is left lying, where it says Joel's
			// no for the hour itself (machine-ask-bounds.ts), and the answer is
			// still his: the other machine holds itself to it too. A refusal
			// the daemon made before he saw a line is no no of his: nothing
			// is kept for it, and the next ask reaches him.
			if (isHisNo(answer)) {
				left = !(await keepNo(bounded, what));
				if (left) at.says?.(NO_UNKEPT);
			}
			return answerSaid(answer);
		}
		// The daemon leaves this mark as it starts the command, on Joel's yes.
		if (existsSync(join(folder, `${id}.releasing`))) {
			at.released?.();
			return {
				state: "stopped",
				why: "stopped once Joel had said yes, with its command running; how that ended isn't known",
			};
		}
		return { state: "stopped", why: "taken back before Joel answered" };
	} finally {
		if (!left) takeAsk(folder, id);
	}
}

/** What this machine is told where Joel's no couldn't be written beside the asks. */
export const NO_UNKEPT =
	"Joel's no couldn't be kept beside the asks, so the answered ask is left among them to say it for the hour";

/** How `pi-machine-ask` is asked, said on `--help`. */
export const MACHINE_ASK_HELP = `pi-machine-ask: files a secret ask a session on another machine sent, on this one.

  pi-machine-ask file --from MACHINE [--session ADDRESS] [--quest ID --quest-title TITLE] [--told PROGRAM]

The ask is read from stdin: JSON of kind ${MACHINE_ASK_KIND} with item, argv (a
list of words), why, given and minutes. It is put to Joel marked as from
MACHINE, and its command runs here in an empty folder, this machine's home
out of reach. One line of JSON says how it ended: state, exit, output
(the value masked where it shows as it is), cut and why.

An ask that also says tree and sealedTo runs its command on MACHINE, in
that folder there, and nothing here: on a yes its line says state sealed
and sealed, the value sealed to that key, which MACHINE's session opens.

A machine has one ask waiting on Joel at a time, and the same item and
command isn't asked for it again within an hour of his no: either is
refused here, unseen.

  --from MACHINE         the machine the ask came from, as this node knows it
  --session ADDRESS      the asking session's address there
  --quest ID             its hypha, said with --quest-title
  --quest-title TITLE    the hypha's title, as one line
  --told PROGRAM         run as PROGRAM released --room MACHINE --name ITEM
                         once the item was released, so the day's card
                         counts it

It exits 0 when the command ran or its value went back sealed, 1 when
neither, and 2 when asked wrongly.
`;

/** What `pi-machine-ask` was asked to do. */
export type MachineAskAsked =
	| { readonly help: true }
	| { readonly wrong: string }
	| {
			readonly machine: string;
			readonly session?: string;
			readonly quest?: { readonly id: string; readonly title: string };
			/** The program told of a release, if any. */
			readonly told?: string;
	  };

/** The options `pi-machine-ask file` takes, each with one value. */
const OPTIONS: ReadonlySet<string> = new Set([
	"--from",
	"--session",
	"--quest",
	"--quest-title",
	"--told",
]);

/**
 * What `pi-machine-ask`'s words ask for: help, a filing with where the ask
 * came from, or what is wrong with them. Nothing is guessed: a word it
 * doesn't know, an option said twice or without its value, and a quest
 * with no title are each wrong.
 */
export function machineAskAsked(words: readonly string[]): MachineAskAsked {
	if (words.includes("--help") || words.includes("-h")) return { help: true };
	const [verb, ...rest] = words;
	if (verb !== "file") {
		return {
			wrong: verb
				? `${verb} is nothing it does; it files an ask with "file"`
				: 'say what to do: "file", or --help',
		};
	}
	const said = new Map<string, string>();
	for (let at = 0; at < rest.length; at += 2) {
		const option = rest[at] ?? "";
		const value = rest[at + 1];
		if (!OPTIONS.has(option))
			return { wrong: `${option} is no option of file` };
		if (value === undefined) return { wrong: `${option} needs a value` };
		if (said.has(option)) return { wrong: `${option} is said twice` };
		said.set(option, value);
	}
	const machine = said.get("--from");
	if (machine === undefined) {
		return { wrong: "--from must name the machine the ask came from" };
	}
	const id = said.get("--quest");
	const title = said.get("--quest-title");
	if ((id === undefined) !== (title === undefined)) {
		return { wrong: "--quest and --quest-title go together" };
	}
	const session = said.get("--session");
	const told = said.get("--told");
	return {
		machine,
		...(session === undefined ? {} : { session }),
		...(id === undefined || title === undefined
			? {}
			: { quest: { id, title } }),
		...(told === undefined ? {} : { told }),
	};
}

/**
 * The item's name in a body that was filed, for telling the day's card
 * of its release: the reference as it was asked, never a value.
 */
export function itemAsked(body: string): string | undefined {
	const ask = machineAskOf(body);
	return "refused" in ask ? undefined : ask.item;
}

/** An answer as the other machine is told it: its fields and nothing more. */
function answerSaid(answer: SecretAnswer): MachineAnswer {
	return {
		state: answer.state,
		...(answer.exit === undefined ? {} : { exit: answer.exit }),
		...(answer.output === undefined ? {} : { output: answer.output }),
		...(answer.cut === undefined ? {} : { cut: answer.cut }),
		...(answer.sealed === undefined ? {} : { sealed: answer.sealed }),
		why: answer.why,
	};
}
