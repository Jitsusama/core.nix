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
 * would be. With `--dropped` nothing is laid: the landing was named
 * ahead and is not taken, so what the session's passes left here is
 * taken away (scratch-ahead-laid.ts's `passesDropped`), and its one
 * line says whether anything of them stood.
 *
 * An ask refused because another process holds the session's
 * passes (scratch-ahead-held.ts) says `held` on its failed line,
 * on either machine: asked again once that process has ended, it is
 * answered, where any other failure would fail the same way again.
 *
 * A session's trees go by a road of their own, and hang on the
 * same two asks ({@link TreesAhead}): what they are named as is
 * written in the ahead file beside the pass, and they are cut from
 * it once the pass is laid, inside the hold the laying took. A
 * session whose scratch is worth no pass is then sent one that
 * holds nothing of it, which the landing lays nothing for.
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
import { isRecord } from "../record.ts";
import { handoverOf } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { messageOf } from "./message.ts";
import { aheadFileOf, aheadNamedIn } from "./scratch-ahead.ts";
import { HELD_BY_ANOTHER } from "./scratch-ahead-held.ts";
import {
	folderHeld,
	laidAlone,
	type PassLaid,
	type PassLaying,
	passesDropped,
} from "./scratch-ahead-laid.ts";
import { type How, passAhead, passLanded } from "./scratch-ahead-packed.ts";
import { treesAheadRoad } from "./trees-ahead-road.ts";

/** A session's id as a file's name may hold it. */
const SESSION_ID = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

/** A pass's number as a word: a whole number from one up. */
const PASS = /^[1-9][0-9]{0,8}$/;

/** The most of an ahead file that is read: what a node reads of one. */
const AHEAD_FILE_MOST = 4 * 1024 * 1024;

/** How many of the paths a pass left out its line names. */
const STAYED_SAID = 10;

const HOW =
	"Say whose scratch and where: pi-carry ahead HYPHA --session ID --to MACHINE [--whole | --landed PASS] on the machine the session runs on, or pi-carry ahead HYPHA --session ID --from MACHINE [--dropped] on the machine its scratch is sent to.";

/** What an ask of another form is refused with where it names a pass. */
export const PASS_ELSEWHERE =
	"Only a pass ahead takes --whole, --landed or --dropped: pi-carry ahead HYPHA --session ID --to MACHINE [--whole | --landed PASS], or --from MACHINE [--dropped].";

/** Whose scratch an ask is of. */
interface Whose {
	readonly quest: string;
	readonly session: string;
}

/** A session's trees at the machine its passes are sent to. */
interface TreesFrom extends Whose {
	/** The machine the session runs on. */
	readonly from: string;
	/**
	 * What its ahead file names them as; left out where the landing
	 * is dropped, so those cut ahead for it are taken away.
	 */
	readonly trees?: unknown;
}

/**
 * What names a session's trees beside its pass and cuts them where
 * the pass is laid: the trees' own road, which a pass only calls.
 */
export interface TreesAhead {
	/**
	 * What the session's ahead file is to say under `trees`, on the
	 * machine it runs on; nothing where it holds none.
	 */
	readonly named: (whose: Whose) => Promise<unknown>;
	/**
	 * Cuts what `of` names on the machine the passes are sent to,
	 * inside the hold on the session's folder there, and answers
	 * what the ask's line says under `trees`. What it throws fails
	 * no laying: the line says it under `trees.not`.
	 */
	readonly cut: (of: TreesFrom) => Promise<unknown>;
}

/** The words of an ask that are set or not: `--whole` and `--dropped`. */
export interface Marks {
	readonly whole?: boolean | undefined;
	readonly dropped?: boolean | undefined;
}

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
	/** The session's trees' road; left out where nothing names them. */
	readonly trees?: TreesAhead;
}

/** What an ask's flags may hold. */
type Flags = Readonly<Record<string, string | undefined>>;

/** An ask to pack a pass for the machine `to`, or keep one as landed there. */
interface Sends extends Whose {
	readonly to: string;
	readonly landed?: number;
	readonly whole: boolean;
}

/**
 * An ask to lay the pass the machine `from` sent, or to take away
 * what its passes left where the landing is dropped.
 */
interface Lays extends Whose {
	readonly from: string;
	readonly dropped: boolean;
}

/** `positionals`, `values` and `marks` as an ask, or nothing where they are none. */
function askedIn(
	positionals: readonly string[],
	values: Flags,
	marks: Marks,
): Sends | Lays | undefined {
	const whole = marks.whole === true;
	const dropped = marks.dropped === true;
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
		return { quest, session, from, dropped };
	}
	if (!isMachineName(to) || dropped) return undefined;
	if (landed === undefined) return { quest, session, to, whole };
	if (whole || !PASS.test(landed)) return undefined;
	return { quest, session, to, whole, landed: Number(landed) };
}

/** What an ask says, and what it exits with. */
interface Answer {
	readonly line: object;
	readonly code: number;
}

/** What a failed line says beside its why where another process held the passes. */
const HELD = { held: true };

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
		const kept = passLanded(passing, asked.landed);
		if (kept === "held") {
			return failed(
				`Pass ${asked.landed} of ${session}'s wasn't kept as landed: ${HELD_BY_ANOTHER}.`,
				HELD,
			);
		}
		if (!kept) {
			return failed(
				`Pass ${asked.landed} is none this machine sent ${to} of ${session}'s scratch.`,
			);
		}
		return { line: { kind: "ahead", session, landed: asked.landed }, code: 0 };
	}
	const trees = await at.trees?.named({ quest, session });
	const passed = await passAhead(passing, {
		...at.how,
		whole: asked.whole,
		...(trees === undefined ? {} : { trees }),
	});
	if ("not" in passed) {
		const why = `No pass of ${session}'s scratch was written: ${passed.not}.`;
		return passed.failed
			? failed(why, passed.held ? HELD : {})
			: { line: { kind: "ahead", session, not: passed.not }, code: 0 };
	}
	if ("stands" in passed) {
		return { line: { kind: "ahead", session, ...passed }, code: 0 };
	}
	const { parts, ...pass } = passed;
	const line = { kind: "ahead", session, ...pass, parts: parts.length };
	return { line, code: 0 };
}

/**
 * What an ask's line says of the session's trees once `of` is cut:
 * nothing where nothing cuts trees here, and why under `not` where
 * the cutting threw, which fails no laying.
 */
async function treesCut(
	at: AheadAt,
	of: TreesFrom,
): Promise<{ readonly trees?: unknown }> {
	if (at.trees === undefined) return {};
	try {
		return { trees: await at.trees.cut(of) };
	} catch (error) {
		return { trees: { not: messageOf(error) } };
	}
}

/**
 * Takes away what a session's passes left on the machine they were
 * sent to, and the trees cut ahead for it, where its landing there
 * is dropped.
 */
async function dropped(
	asked: Lays,
	scratch: string,
	at: AheadAt,
): Promise<Answer> {
	const { quest, session, from } = asked;
	// No scratch here holds no pass, and none is made to hold one in.
	const stands =
		lstatSync(scratch, { throwIfNoEntry: false })?.isDirectory() === true;
	const letGo = stands ? folderHeld({ scratch, from, session }) : () => {};
	if (letGo === undefined) {
		return failed(
			`Nothing of ${session}'s passes was taken away: ${HELD_BY_ANOTHER}.`,
			HELD,
		);
	}
	try {
		const had = stands && passesDropped({ scratch, from, session });
		const cut = await treesCut(at, { quest, session, from });
		return { line: { kind: "ahead-dropped", session, had, ...cut }, code: 0 };
	} finally {
		letGo();
	}
}

/** What came of a laying another process held the folder against. */
const UNHELD: PassLaid = { not: HELD_BY_ANOTHER };

/**
 * Lays `laying`'s pass, the folder held for this process alone. A
 * pass that holds nothing of the scratch lays nothing, and leaves
 * whichever pass stands here as it stood.
 */
function laidHeld(laying: PassLaying): PassLaid {
	const { said } = laying;
	if (!said.bare) return laidAlone(laying);
	return { pass: said.pass, whole: false, files: 0, bytes: 0, stayed: [] };
}

/** Lays the pass a session's ahead file names, on the machine it is sent to. */
async function laid(
	asked: Lays,
	scratch: string,
	at: AheadAt,
): Promise<Answer> {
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
	const laying = { scratch, from, session, said, now: at.now };
	const letGo = folderHeld(laying);
	try {
		const pass = letGo === undefined ? UNHELD : laidHeld(laying);
		if ("not" in pass) {
			const whole = pass.wholeNext ? { wholeNext: true } : {};
			const next = letGo === undefined ? HELD : whole;
			return failed(
				`Pass ${said.pass} of ${session}'s wasn't laid: ${pass.not}.`,
				next,
			);
		}
		const named = isRecord(read) ? read.trees : undefined;
		const cut = await treesCut(at, { quest, session, from, trees: named });
		const { stayed, ...stands } = pass;
		const line = {
			kind: "ahead-laid",
			session,
			...stands,
			stayed: stayed.slice(0, STAYED_SAID),
			...(stayed.length > STAYED_SAID
				? { more: stayed.length - STAYED_SAID }
				: {}),
			...(said.bare ? { bare: true } : {}),
			...cut,
		};
		return { line, code: 0 };
	} finally {
		letGo?.();
	}
}

/**
 * Answers `pi-carry ahead` as `positionals`, `values` and `marks`
 * ask it, `at` this machine: says its one line through `say`, an
 * `ahead`, `ahead-laid` or `ahead-dropped` line or
 * `{"kind": "failed", "why"}`, and
 * answers what to exit with. Whatever is thrown on the way is said
 * as that line, so a node that asked is never left with none.
 */
export async function aheadAnswered(
	positionals: readonly string[],
	values: Flags,
	marks: Marks,
	at: AheadAt,
	say: (line: object) => void,
): Promise<number> {
	const asked = askedIn(positionals, values, marks);
	if (asked === undefined) {
		say({ kind: "failed", why: HOW });
		return ASKED_WRONGLY;
	}
	const scratch = join(at.workspaces, asked.quest);
	let answer: Answer;
	try {
		if ("from" in asked && asked.dropped) {
			// A landing that never held the scratch is dropped all the same.
			answer = await dropped(asked, scratch, at);
		} else if (
			lstatSync(scratch, { throwIfNoEntry: false })?.isDirectory() !== true
		) {
			answer = failed(`This machine holds no scratch of ${asked.quest}.`);
		} else if ("to" in asked) {
			answer = await sent(asked, scratch, at);
		} else {
			answer = await laid(asked, scratch, at);
		}
	} catch (error) {
		const thrown = messageOf(error).replace(/\.+$/, "");
		answer = failed(`The ask stopped before it was done: ${thrown}.`);
	}
	say(answer.line);
	return answer.code;
}

/**
 * What `pi-carry`, asked `positionals`, `values` and `marks`, says
 * and exits with where the ask is `ahead`'s to answer: the form
 * itself, and any other form that names a pass, which is refused.
 * Nothing where it is another form's.
 */
export async function aheadOr(
	positionals: readonly string[],
	values: Flags,
	marks: Marks,
	at: () => AheadAt,
	say: (line: object) => void,
): Promise<number | undefined> {
	if (positionals[0] === "ahead") {
		return aheadAnswered(positionals, values, marks, at(), say);
	}
	const marked = marks.whole === true || marks.dropped === true;
	if (!marked && values.landed === undefined) return undefined;
	say({ kind: "failed", why: PASS_ELSEWHERE });
	return ASKED_WRONGLY;
}

/** This machine, as an ask run on it is answered, its trees going by their own road. */
const here = (): AheadAt => ({
	workspaces: questWorkspacesRoot(),
	machine: thisMachine(),
	now: Date.now(),
	trees: treesAheadRoad(),
});

/**
 * Answers `ahead` and exits, where `positionals` ask it, and
 * refuses another form that names a pass ({@link aheadOr}); else
 * nothing. `marks` are the ask's `--whole` and `--dropped`.
 */
export async function aheadAsked(
	positionals: readonly string[],
	values: Flags,
	marks: Marks,
): Promise<void> {
	// What is printed and not yet taken is lost at an exit.
	const taken: Promise<void>[] = [];
	const say = (line: object) => {
		const text = `${JSON.stringify(line)}\n`;
		taken.push(
			new Promise((resolve) => process.stdout.write(text, () => resolve())),
		);
	};
	const code = await aheadOr(positionals, values, marks, here, say);
	if (code === undefined) return;
	await Promise.all(taken);
	process.exit(code);
}
