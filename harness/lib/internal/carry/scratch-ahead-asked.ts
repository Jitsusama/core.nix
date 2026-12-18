/**
 * `pi-carry ahead`: a pass ahead of a carry (scratch-ahead.ts), as
 * a node asks one of the harness on each of the two machines.
 *
 * On the machine a session runs on, `--to` names the machine its
 * scratch is sent to: a pass is packed (scratch-ahead-packed.ts)
 * and its one line says the pass, the pass it follows and how many
 * parts the node is to send; or the pass that stands, where nothing
 * changed since; or why there is none, as for a scratch that packs
 * and lays within two seconds of a move. With `--landed` nothing is
 * packed: the node says a pass stands whole where it was sent, and
 * the next pass builds on it. With `--whole` the pass holds the
 * scratch whole, which is what a machine that lost the passes
 * before it asks for.
 *
 * On the machine it is sent to, `--from` names the machine the
 * session runs on: the pass its ahead file names, in that machine's
 * handover here, is laid from the parts the node brought
 * (scratch-ahead-laid.ts), and its one line says the pass that
 * stands and whether whole. Where it isn't laid, the failed line
 * says `wholeNext` where only a pass that holds the scratch whole
 * would be.
 *
 * Nothing here orders a carry or names a landing: whoever would
 * move the session does, and passes the number of the pass that
 * stands in its order (lib/mesh/steer-who.ts's `ahead`).
 */

import { lstatSync } from "node:fs";
import { join } from "node:path";
import { readPlain } from "../../core/work/plain-file.ts";
import { isMachineName, thisMachine } from "../machine/machine.ts";
import { isHyphaId } from "../quest/creation/id.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { handoverOf } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { messageOf } from "./message.ts";
import { aheadFileOf, aheadNamedIn } from "./scratch-ahead.ts";
import { layPass } from "./scratch-ahead-laid.ts";
import { type How, passAhead, passLanded } from "./scratch-ahead-packed.ts";

/** A session's id as a file's name may hold it. */
const SESSION_ID = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** A pass's number as a word: a whole number from one up. */
const PASS = /^[1-9][0-9]{0,8}$/;

/** The most of an ahead file that is read: what a node reads of one. */
const AHEAD_FILE_MOST = 4 * 1024 * 1024;

/** How many of the paths a pass left out its line names. */
const STAYED_SAID = 10;

const HOW =
	"Say whose scratch and where: pi-carry ahead HYPHA --session ID --to MACHINE [--whole | --landed PASS] on the machine the session runs on, or pi-carry ahead HYPHA --session ID --from MACHINE on the machine its scratch is sent to.";

/** What an ask of another form is refused with where it names a pass. */
export const PASS_ELSEWHERE =
	"Only a pass ahead takes --whole or --landed: pi-carry ahead HYPHA --session ID --to MACHINE [--whole | --landed PASS].";

/** Where an ask is answered: this machine, and its clock. */
export interface AheadAt {
	/** The folder quests' scratches lie in here. */
	readonly workspaces: string;
	/** This machine's name. */
	readonly machine: string;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** How a pass is packed; a test names its own. */
	readonly how?: How;
}

/** What an ask's flags may hold. */
type Flags = Readonly<Record<string, string | undefined>>;

/** Whose scratch an ask is of. */
interface Whose {
	readonly quest: string;
	readonly session: string;
}

/** An ask to pack a pass for the machine `to`, or keep one as landed there. */
interface Sends extends Whose {
	readonly to: string;
	readonly landed?: number;
	readonly whole: boolean;
}

/** An ask to lay the pass the machine `from` sent. */
interface Lays extends Whose {
	readonly from: string;
}

/** `positionals` and `values` as an ask, or nothing where they are none. */
function askedIn(
	positionals: readonly string[],
	values: Flags,
	whole: boolean,
): Sends | Lays | undefined {
	const [, quest, ...more] = positionals;
	const { session, to, from, landed, ...others } = values;
	if (quest === undefined || more.length > 0 || !isHyphaId(quest)) {
		return undefined;
	}
	if (Object.values(others).some((word) => word !== undefined)) {
		return undefined;
	}
	if (session === undefined || !SESSION_ID.test(session)) return undefined;
	if ((to === undefined) === (from === undefined)) return undefined;
	if (from !== undefined) {
		if (!isMachineName(from) || whole || landed !== undefined) return undefined;
		return { quest, session, from };
	}
	if (!isMachineName(to)) return undefined;
	if (landed === undefined) return { quest, session, to, whole };
	if (whole || !PASS.test(landed)) return undefined;
	return { quest, session, to, whole, landed: Number(landed) };
}

/** What an ask says, and what it exits with. */
interface Answer {
	readonly line: object;
	readonly code: number;
}

/** A failed line saying `why`, and the exit that goes with it. */
function failed(why: string, more: object = {}): Answer {
	return { line: { kind: "failed", why, ...more }, code: 1 };
}

/** Packs a pass, or keeps one as landed, on the machine the session runs on. */
async function sent(
	asked: Sends,
	scratch: string,
	at: AheadAt,
): Promise<Answer> {
	const { quest, session, to } = asked;
	const { machine } = at;
	// A machine that lays a pass lays a hidden name below the top.
	const passing = { scratch, quest, session, machine, to, hiddenGoes: true };
	if (asked.landed !== undefined) {
		if (!passLanded(passing, asked.landed)) {
			return failed(
				`Pass ${asked.landed} is none this machine sent ${to} of ${session}'s scratch.`,
			);
		}
		return { line: { kind: "ahead", session, landed: asked.landed }, code: 0 };
	}
	const passed = await passAhead(passing, { ...at.how, whole: asked.whole });
	if ("not" in passed) {
		return passed.failed
			? failed(`No pass of ${session}'s scratch was written: ${passed.not}.`)
			: { line: { kind: "ahead", session, not: passed.not }, code: 0 };
	}
	if ("stands" in passed) {
		return { line: { kind: "ahead", session, stands: passed.stands }, code: 0 };
	}
	const { parts, ...pass } = passed;
	const line = { kind: "ahead", session, ...pass, parts: parts.length };
	return { line, code: 0 };
}

/** Lays the pass a session's ahead file names, on the machine it is sent to. */
function laid(asked: Lays, scratch: string, at: AheadAt): Answer {
	const { quest, session, from } = asked;
	const file = join(
		handoverOf(at.workspaces, quest, from),
		aheadFileOf(session),
	);
	const text = readPlain(file, AHEAD_FILE_MOST + 1);
	if (text === undefined || Buffer.byteLength(text) > AHEAD_FILE_MOST) {
		return failed(
			`No ahead file of ${session} from ${from} is here to read, or one past what is read of one.`,
		);
	}
	let read: unknown;
	try {
		read = JSON.parse(text);
	} catch {
		// No JSON is no ahead file, as the reader below says.
		read = undefined;
	}
	const said = aheadNamedIn(read, session);
	if (typeof said === "string") {
		return failed(`No pass of ${session}'s was laid: ${said}.`);
	}
	if (said.to !== at.machine) {
		return failed(
			`No pass of ${session}'s was laid: its ahead file is for ${said.to}, not this machine.`,
		);
	}
	const pass = layPass({ scratch, from, session, said, now: at.now });
	if ("not" in pass) {
		const next = pass.wholeNext ? { wholeNext: true } : {};
		return failed(
			`Pass ${said.pass} of ${session}'s wasn't laid: ${pass.not}.`,
			next,
		);
	}
	const { stayed, ...stands } = pass;
	const line = {
		kind: "ahead-laid",
		session,
		...stands,
		stayed: stayed.slice(0, STAYED_SAID),
		...(stayed.length > STAYED_SAID
			? { more: stayed.length - STAYED_SAID }
			: {}),
	};
	return { line, code: 0 };
}

/**
 * Answers `pi-carry ahead` as `positionals`, `values` and `whole`
 * ask it, `at` this machine: says its one line through `say`, an
 * `ahead` or `ahead-laid` line or `{"kind": "failed", "why"}`, and
 * answers what to exit with. Whatever is thrown on the way is said
 * as that line, so a node that asked is never left with none.
 */
export async function aheadAnswered(
	positionals: readonly string[],
	values: Flags,
	whole: boolean,
	at: AheadAt,
	say: (line: object) => void,
): Promise<number> {
	const asked = askedIn(positionals, values, whole);
	if (asked === undefined) {
		say({ kind: "failed", why: HOW });
		return ASKED_WRONGLY;
	}
	const scratch = join(at.workspaces, asked.quest);
	let answer: Answer;
	try {
		if (lstatSync(scratch, { throwIfNoEntry: false })?.isDirectory() !== true) {
			answer = failed(`This machine holds no scratch of ${asked.quest}.`);
		} else if ("to" in asked) {
			answer = await sent(asked, scratch, at);
		} else {
			answer = laid(asked, scratch, at);
		}
	} catch (error) {
		const thrown = messageOf(error).replace(/\.+$/, "");
		answer = failed(`The ask stopped before it was done: ${thrown}.`);
	}
	say(answer.line);
	return answer.code;
}

/**
 * What `pi-carry`, asked `positionals`, `values` and `whole`, says
 * and exits with where the ask is `ahead`'s to answer: the form
 * itself, and any other form that names a pass, which is refused.
 * Nothing where it is another form's.
 */
export async function aheadOr(
	positionals: readonly string[],
	values: Flags,
	whole: boolean,
	at: () => AheadAt,
	say: (line: object) => void,
): Promise<number | undefined> {
	if (positionals[0] === "ahead") {
		return aheadAnswered(positionals, values, whole, at(), say);
	}
	if (!whole && values.landed === undefined) return undefined;
	say({ kind: "failed", why: PASS_ELSEWHERE });
	return ASKED_WRONGLY;
}

/** This machine, as an ask run on it is answered. */
const here = (): AheadAt => ({
	workspaces: questWorkspacesRoot(),
	machine: thisMachine(),
	now: Date.now(),
});

/**
 * Answers `ahead` and exits, where `positionals` ask it, and
 * refuses another form that names a pass ({@link aheadOr}); else
 * nothing. `whole` is the ask's `--whole`.
 */
export async function aheadAsked(
	positionals: readonly string[],
	values: Flags,
	whole: boolean,
): Promise<void> {
	// What is printed and not yet taken is lost at an exit.
	const taken: Promise<void>[] = [];
	const say = (line: object) => {
		const text = `${JSON.stringify(line)}\n`;
		taken.push(
			new Promise((resolve) => process.stdout.write(text, () => resolve())),
		);
	};
	const code = await aheadOr(positionals, values, whole, here, say);
	if (code === undefined) return;
	await Promise.all(taken);
	process.exit(code);
}
