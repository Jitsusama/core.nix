/**
 * Why show_person refuses a look that asks nothing back and would
 * open only a session's window.
 *
 * Joel, 16 December 2026, four times in an hour, to the cells his
 * look list sent him to: "what do you want from me?", "my look list
 * sent me here, what is up?". And on 11 December: "i go to the cells
 * and they say they were just letting me know, but the iteeem tells me
 * nothing about what they are wanting to let me know". Two lays made
 * such a row. A terminal look with no choices opens a session's
 * window, which holds nothing addressed to him. And on a worker
 * machine, whose looks cross as wants (../look-want.ts), a look his
 * launcher can't open where he reads it was drawn as a row leading to
 * its session: a diff, an address neither https nor a place of the
 * launcher, a file none of whose words went. Of the 35 looks laid on one such machine in the day
 * before this, 15 were these: 12 terminals and 3 files that were
 * not there.
 *
 * So each is refused as it is laid, before anything is kept, and its
 * session is told what to lay instead: the thing it reports, or no
 * look. A launcher that lists no such row tells the session whose
 * look it drops nothing, so the refusal here is the only word that
 * session gets. A look with choices is left alone
 * whatever it opens: its row is where he answers, which is how a
 * session asks him something, at its own window where it has nothing
 * else to open.
 *
 * What the launcher opens is its own rule, said again in
 * lib/mesh/looks/opens-there.ts and held to it by hand.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { questsDir } from "../../../lib/internal/paths.ts";
import type { Pointing } from "../../../lib/mesh/looks/looks.ts";
import {
	namesPicture,
	opensThere,
} from "../../../lib/mesh/looks/opens-there.ts";
import { CALL_AGAIN } from "../../../lib/mesh/looks/target.ts";
import { keepingBy, readableBy } from "../look-want.ts";
import { type Carried, carriedBy, carriedParts } from "./look-carried.ts";

/**
 * The other road a refusal here names. What the session reports
 * must still reach the person by a road that says something, so a
 * session with nothing to point at says it in its reply.
 */
const OR_NO_LOOK = "or say it in your reply to them and lay no look.";

/**
 * The fields a refusal here names, written as code so a model reads
 * each as a field of the call and not as prose.
 */
const KIND_AND_TARGET = "`kind` and `target`";

/**
 * What show_person answers a terminal look that asks nothing back.
 * It names both roads in under 240 characters, so it is said more
 * briefly than the one below, which carries what a file must hold.
 */
const TERMINAL_ASKS_NOTHING = `A look that asks nothing back can't open a session's window. Call show_person with ${KIND_AND_TARGET} set to what you report (a page, a change, a file) and \`happened\` to what changed for them, or say it in your reply and lay no look.`;

/** What it answers one only its own machine opens, for `why`. */
function onlyHere(why: string): string {
	return `A look that asks nothing back must open on the person's machine; this one can't: ${why}. ${CALL_AGAIN} ${KIND_AND_TARGET} set to what opens there (an https page or change, a place of their launcher by its mycelium: link, a file whose words go with it), ${OR_NO_LOOK}`;
}

/**
 * What a look's file carries to the person's machine: its words alone
 * where `kept` is false, which reads the file and writes nothing, and
 * with its whole file kept in a quest's record where it is true.
 */
export type Carrying = (kept: boolean) => Carried | undefined;

/**
 * What the file `pointing` names carries for the session of `ctx`, on
 * `quest` where it is on one: read and kept as raising its look would
 * read and keep it (../look-want.ts), so what is judged here is what
 * then crosses.
 */
export function carryingBy(
	pointing: Pointing,
	ctx: ExtensionContext | undefined,
	quest: string | undefined,
): Carrying {
	return (kept) =>
		carriedBy(
			pointing,
			readableBy(ctx),
			kept ? keepingBy(ctx, questsDir(), quest) : undefined,
		);
}

/**
 * Why a file's look opens nothing on the person's machine, or nothing
 * where it opens there, for a session on `quest`. Its whole file is
 * kept only for a picture, the one file with no words a launcher
 * opens, so a look refused leaves no copy behind it but a picture's
 * that another quest's record already held.
 */
function fileRefusal(
	pointing: Pointing,
	quest: string | undefined,
	carrying: Carrying,
): string | undefined {
	const { kind, target } = pointing;
	const opens = (carried: Carried | undefined) =>
		opensThere({ kind, target, ...carriedParts(carried) }, quest);
	const words = carrying(false);
	if (opens(words)) return undefined;
	if (words?.text !== undefined) return "its words are blank";
	if (words?.binary !== true || !namesPicture(target)) {
		return `none of its words go with it, since ${words?.wordless ?? "it names no file"}`;
	}
	const whole = carrying(true);
	if (opens(whole)) return undefined;
	const kept = whole?.kept;
	return kept !== undefined && "none" in kept
		? `it is a picture no hypha's record keeps, since ${kept.none}`
		: "it is a picture kept in another hypha's record than this session's own";
}

/**
 * What a session is told of choices that give the person nothing to
 * choose. One press is sometimes a real ask, the press granting a
 * thing and leaving it the no, so it says how such an ask is put.
 */
export const NO_REAL_CHOICE =
	"This one's choices gave the person nothing to choose (one alone, or all with the same `follows`), so it asks nothing back. Where one press would grant something, ask with the no beside it: two choices that lead to different things, each with its own `follows`.";

/** What it is told beside, where the look was laid all the same. */
export const WENT_AS_READ =
	"It went as a look to read, and no pick comes back.";

/**
 * Whether `pointing` names choices that give the person nothing to
 * choose: one alone, or several whose follows all say one thing. A
 * press that only says it was read is no answer (Joel, 11 December
 * 2026: "the item tells me nothing about what they are wanting to
 * let me know"). One that takes his own words still asks.
 */
export function offersNoChoice(pointing: Pointing): boolean {
	const labels = pointing.choices ?? [];
	if (labels.length === 0 || pointing.words === true) return false;
	const led = new Set(
		(pointing.follows ?? []).map((one) => one.trim().toLowerCase()),
	);
	return labels.length === 1 || led.size === 1;
}

/**
 * `pointing` as the read it is: without its choices, what follows
 * them and the stake only a choice carries.
 */
export function asRead(pointing: Pointing): Pointing {
	const { choices: _, follows: __, stake: ___, ...read } = pointing;
	return read;
}

/**
 * Why `pointing` is refused for asking nothing back and opening only
 * a session's window, or nothing where it may be laid: a terminal on
 * every machine; and where `crossing` says its looks cross as wants,
 * as a worker machine's do, whatever the person's launcher opens
 * nothing of where they read it, for a session on `quest` whose file
 * `carrying` reads. A look with choices, or one that takes the
 * person's words, asks, and is never refused here.
 */
export function onlyWindowRefusal(
	pointing: Pointing,
	crossing: boolean,
	quest: string | undefined,
	carrying: Carrying,
): string | undefined {
	const asks = (pointing.choices?.length ?? 0) > 0 || pointing.words === true;
	if (asks) return undefined;
	const { kind, target } = pointing;
	if (kind === "terminal") return TERMINAL_ASKS_NOTHING;
	if (!crossing) return undefined;
	if (kind === "diff") return onlyHere("their launcher opens no diff");
	if (kind === "file") {
		const why = fileRefusal(pointing, quest, carrying);
		return why === undefined ? undefined : onlyHere(why);
	}
	return opensThere({ kind, target }, quest)
		? undefined
		: onlyHere(
				"their launcher opens only an https address, a page of its own sites or a place of its own",
			);
}
