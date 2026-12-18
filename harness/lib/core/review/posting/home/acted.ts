/**
 * An act the person's own machine makes for a machine the host
 * refuses: how it is asked, and what is said where it was not made.
 *
 * A review goes this way by `asked.ts`. A pull's branch brought up
 * from its base (`update.ts`) and a push to the branch of the
 * person's own open pull (`push.ts`) go the same way, and this is
 * what the two share: the ask, `mycelium act NAME --on HOME [--input]
 * -- WORD`, asked again a few times where that machine is busy with
 * another's, and one sentence for each way it ends, saying the
 * machine, the cause and a way on. The cause is quoted from the line
 * the program or the node wrote, since that machine judged the act
 * from what the host told it and this one can't ask the host.
 *
 * Each of these acts can be asked twice: that machine writes nothing
 * a second time, so an answer that was cut is mended by asking again.
 */

import { setTimeout as waited } from "node:timers/promises";
import {
	ASK_AGAIN_MS,
	ASKS_MOST,
	type HomeRoad,
	type Ran,
} from "../../../web/at-home.ts";
import { ENDS } from "./wire.ts";

/** How `mycelium act` ends where no act ran, its reason in one line. */
const ENDS_REFUSED = 255;

/** What a refusal mended by asking again says, in the node's words. */
const ASK_AGAIN = "ask it again";

/** What the node's and a program's own lines open with. */
const OPENS = /^(?:mycelium(?: act)?|pi-[a-z-]+-at-home): /;

/** The most of another machine's line a refusal quotes. */
const QUOTE_MOST = 400;

/** Why the person's own machine made no such act. */
export type HomeActRefusal =
	/** This session is fenced strict, and a strict session asks no act. */
	| "strict"
	/** No machine made this one, so it has no such road. */
	| "no-road"
	/** This machine could not make what the ask carries. */
	| "unmade"
	/** The word or what was fed was in no shape that machine reads. */
	| "shape"
	/** The host no longer holds what the ask read of it. */
	| "moved"
	/** Nothing the host says lets the act be made there. */
	| "held"
	/** That machine was busy with others' each time it was asked. */
	| "busy"
	/** The node began nothing: home not reached, or no such act taken. */
	| "node"
	/** The answer was cut short, so whether it was made is not known. */
	| "cut"
	/** That machine could not make it. */
	| "failed";

/** An act the person's own machine did not make, said in words. */
export class HomeActRefused extends Error {
	readonly kind: HomeActRefusal;

	constructor(kind: HomeActRefusal, said: string) {
		super(said);
		this.name = "HomeActRefused";
		this.kind = kind;
	}
}

/** One act, as it is asked and spoken of. */
export interface HomeAct {
	/** The act's name, as that machine declares it. */
	readonly act: string;
	/** Its one word: an address on a host the act's row lists. */
	readonly word: string;
	/** What it is fed on standard input, where its row takes one. */
	readonly input?: string | Uint8Array;
	/** What it does, as a noun's words: "the update of X's branch". */
	readonly what: string;
	/** The way on where the host holds something else than was read. */
	readonly moved: string;
}

/**
 * Where an act goes that this road does not make: to the person's
 * steward, and never to the person as a word to give.
 */
const TO_THE_STEWARD =
	"Tell the person's steward what was to be written and where (mesh_send to: person), so it is done from a machine the host answers. Ask the person for no word and lay no row for it.";

/** Said of every ending but one whose outcome is not known. */
const NONE = "Nothing was written.";

/** One line of another machine's words, short enough to quote. */
function quoted(said: string): string {
	const line = said.replace(OPENS, "").replace(/\s+/g, " ").trim();
	return line.length <= QUOTE_MOST
		? line
		: `${line.slice(0, QUOTE_MOST - 3)}...`;
}

/** What a strict session is told, which asks nothing of its node. */
export function strictRefusal(of: HomeAct): HomeActRefused {
	return new HomeActRefused(
		"strict",
		`The host refuses this machine by its address, so ${of.what} is made from the person's own machine, and this session is fenced strict, which asks its node for no act. ${NONE} Tell the session that asked for this work, fenced looser, which asks it with its own tools.`,
	);
}

/** What each ending says: the machine, the cause, then a way on. */
function refused(of: HomeAct, ran: Ran, asks: number): HomeActRefused {
	const line = quoted(ran.stderr);
	if (ran.code === ENDS.shape) {
		return new HomeActRefused(
			"shape",
			`The person's own machine took no ask for ${of.what}: "${line}". ${NONE} Where that line names that machine's list of hosts, this road writes nothing there. ${TO_THE_STEWARD}`,
		);
	}
	if (ran.code === ENDS.moved) {
		return new HomeActRefused(
			"moved",
			`The person's own machine did not make ${of.what}: "${line}". ${NONE} ${of.moved}`,
		);
	}
	if (ran.code === ENDS.held) {
		return new HomeActRefused(
			"held",
			`The person's own machine does not make ${of.what}: "${line}". ${NONE} That is judged there from what the host says, and nothing a session says of who asked changes it. ${TO_THE_STEWARD}`,
		);
	}
	if (ran.code === ENDS_REFUSED && ran.stderr.includes(ASK_AGAIN)) {
		return new HomeActRefused(
			"busy",
			`The person's own machine makes one such act at a time for other machines and was busy with others' each of the ${asks} times this machine asked, so it did not make ${of.what}: "${line}". ${NONE} Ask again in a few minutes.`,
		);
	}
	if (ran.code === ENDS_REFUSED) {
		return new HomeActRefused(
			"node",
			`This machine asked its node for ${of.what} from the person's own machine, and nothing began there: "${line}". ${NONE} Where that line says an ask works, ask again. Where it says no such act is declared or taken, this road is not laid yet. ${TO_THE_STEWARD}`,
		);
	}
	if (ran.code === ENDS.failed) {
		return new HomeActRefused(
			"failed",
			`The person's own machine could not make ${of.what}: "${line}". ${NONE} Ask again; where it fails the same way, this road does not make it. ${TO_THE_STEWARD}`,
		);
	}
	return new HomeActRefused(
		"cut",
		`The person's own machine was asked for ${of.what}, and its answer did not arrive whole, so whether it was made is not known. Ask again: where it was made, that machine says so and writes nothing twice.`,
	);
}

/** How a program an act runs ended: its answer, or a code and why. */
export type ActEnded =
	| { readonly out: string }
	| { readonly code: number; readonly why: string };

/**
 * End the program `named` as `ended` says: its answer on standard
 * output and 0, or one line on standard error and its code.
 */
export function endAs(named: string, ended: ActEnded): void {
	if ("out" in ended) {
		process.stdout.write(ended.out, () => process.exit(0));
		return;
	}
	const line = `${named}: ${ended.why.replace(/\s+/g, " ").trim()}\n`;
	process.stderr.write(line, () => process.exit(ended.code));
}

/** What an act that was made answered, and the machine that made it. */
export interface HomeActed {
	readonly home: string;
	readonly stdout: string;
}

/**
 * Has the person's own machine make `of`, by `road`: what it
 * answered, read by `whole` as an answer that arrived whole.
 *
 * @throws {HomeActRefused} Where it was not made, or that is not known.
 */
export async function actedAtHome(
	road: HomeRoad,
	of: HomeAct,
	whole: (stdout: string) => boolean,
	signal?: AbortSignal,
): Promise<HomeActed> {
	const pause =
		road.pause ?? ((ms, stop) => waited(ms, undefined, { signal: stop }));
	const home = await road.home(signal);
	if (home === undefined) {
		throw new HomeActRefused(
			"no-road",
			`The host refuses this machine by its address, and no machine made this one, so it has no machine of the person's to make ${of.what} from. ${NONE} Make it from a machine the host answers: where this is the person's own machine, that is this machine once it is on a network the host lists.`,
		);
	}
	const fed = of.input === undefined ? [] : ["--input"];
	const words = ["act", of.act, "--on", home, ...fed, "--", of.word];
	for (let asks = 1; ; asks++) {
		const ran = await road.acts(words, signal, of.input);
		if (ran.code === 0 && whole(ran.stdout)) {
			return { home, stdout: ran.stdout };
		}
		const busy = ran.code === ENDS_REFUSED && ran.stderr.includes(ASK_AGAIN);
		if (!busy || asks >= ASKS_MOST) throw refused(of, ran, asks);
		await pause(ASK_AGAIN_MS, signal);
	}
}
