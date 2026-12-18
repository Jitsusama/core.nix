/**
 * A gate's reads of a head, held to the base the merge lands on.
 *
 * A gate reads the head onto the base as it was, so the base is read
 * on origin before and after (merge-gate.ts), and a base that moved a
 * path the change moves while the gate read is a pair nothing built.
 * That was refused with the word to rebase. On 17 December one
 * machine met that refusal five times in four sessions: main moved
 * about once a minute and the gate's read took as long, a rebase
 * costs a head its gate and its reviewer's yes, and the same merge
 * asked again unchanged went through.
 *
 * So the gate is read again here, against the base as it then
 * stands, up to `GATE_READS` times in all. What says a yes stands
 * past a move is the repository's own: the status its gate writes,
 * read before every run (offer-yes-stands.ts), and the gate itself,
 * run where no yes stands. A merge goes on only from a read the base
 * stood still through, or moved no path of the change's through, so
 * no pair nothing built is merged. Where the base moved under every
 * read the refusal says to merge again as it stands, and a rebase is
 * named only in what the gate itself says.
 *
 * A change that moves a path its repository names as weighed against
 * the whole tree (`wholeTree`, offer-yes-stands.ts) is held closer:
 * a base that moved any path while the gate read is a pair nothing
 * weighed, so the gate reads again. Its yes at the host stands only
 * for the very base it names, and where the gate runs for that and
 * passes, the answer says why it ran.
 */

import type { BoundTarget } from "../../../lib/core/review/index.ts";
import {
	baseTip,
	type Gate,
	gateRefusal,
	type RunGate,
} from "../merge-gate.ts";
import type { OriginsOwn } from "../repo-gate.ts";
import {
	movedUnder,
	type Standing,
	standingYes,
	yesNotTaken,
} from "./offer-yes-stands.ts";
import type { hostedChange } from "./shared.ts";

/** The most times a gate reads one head in one merge. */
export const GATE_READS = 3;

/** A change at its host, as a merge holds it. */
type Hosted = NonNullable<ReturnType<typeof hostedChange>>;

/** What a gate is asked to read, and where. */
export interface GateRead {
	readonly gate: Gate;
	/** Origin's own branch the gate was read at, where the repository named it. */
	readonly own: OriginsOwn | undefined;
	readonly head: string;
	/** The base's name. */
	readonly base: string;
	readonly method: string | undefined;
	readonly cwd: string;
	readonly run: RunGate;
}

/** What the reads came to: a refusal, or the head and the base it lands on. */
type GateReads =
	| { refused: string }
	| {
			passed: string;
			base: { name: string; at: string };
			ran?: Gate;
			stood?: string;
			/** What is said of a base that moved, or of a yes not taken for a path weighed against the whole tree. */
			moved?: string;
	  };

/** A commit as a sentence names it. */
const short = (commit: string) => commit.slice(0, 12);

/**
 * Why the change's head, read again once its gate passed, is not the
 * one the gate read, or nothing when it still is.
 */
export async function headMovedWhileGated(
	head: string,
	bound: BoundTarget,
	change: Hosted,
): Promise<string | undefined> {
	const passed = `The merge gate passed ${short(head)}`;
	let now: string | undefined;
	try {
		now = (await bound.proposal())?.headCommit;
	} catch (error) {
		return `${passed}, but reading the head of ${change.label} again failed: ${error instanceof Error ? error.message : String(error)}. Not merged; merge again once it can be read.`;
	}
	if (!now) {
		return `${passed}, but the head of ${change.label} couldn't be read again afterwards to show nothing landed while it ran. Not merged.`;
	}
	if (now !== head) {
		return `${change.label} moved to ${short(now)} while its merge gate read ${short(head)}, so what would merge is not what the gate passed. Not merged; merge again to gate the new head.`;
	}
	return undefined;
}

/**
 * Read `head` by its gate until a read holds for the base the merge
 * lands on, as the file's header says, or say why none did.
 */
export async function gateReads(
	read: GateRead,
	bound: BoundTarget,
	change: Hosted,
): Promise<GateReads> {
	const { gate, own, head, base, cwd, run } = read;
	const first = await baseTip(base, cwd, run);
	if ("unread" in first) {
		return {
			refused: `Where ${change.label}'s base is on origin couldn't be read in ${cwd} (${first.unread}), so a merge landing while the gate ran couldn't be told. Not merged; ${first.fix}.`,
		};
	}
	// Where the base stood on origin before the read in hand.
	let before = first.at;
	// Each move of the base that cost a read, as the answer says it.
	const voided: string[] = [];
	for (;;) {
		const lead = voided.map((move) => `${move}. `).join("");
		const again = (how: string) =>
			voided.length === 0
				? ""
				: `${lead}So the gate read ${short(head)} again with origin's ${base} at ${short(before)}, and ${how} it.`;
		// Read before the gate runs, so a head that already holds its yes
		// costs no second run of the gate at all.
		const yes: Standing =
			own === undefined
				? { kind: "unnamed" }
				: await standingYes({
						own,
						command: gate.command,
						head,
						base: { name: base, at: before },
						host: bound.provider.id,
						statuses: bound.provider.changes?.statuses?.bind(
							bound.provider.changes,
							change,
						),
						run,
					});
		if (yes.kind === "stands") {
			return {
				passed: head,
				base: { name: base, at: before },
				stood: `${lead}${yes.said}`,
			};
		}
		const whole = yes.kind === "not" ? yes.whole : [];
		// Said by the first read alone: a later one follows a move already said.
		const ranFor =
			yes.kind === "not" && yes.weighed && voided.length === 0
				? yesNotTaken(yes.why)
				: "";
		const refused = await gateRefusal(gate, head, cwd, run, read.method);
		if (refused !== undefined) {
			const said = [
				again("refused"),
				yes.kind === "not" ? yesNotTaken(yes.why) : "",
				refused,
			];
			return { refused: said.filter((line) => line !== "").join("\n") };
		}
		const pushed = await headMovedWhileGated(head, bound, change);
		if (pushed !== undefined) return { refused: pushed };
		const after = await baseTip(base, cwd, run);
		if ("unread" in after) {
			return {
				refused: `The merge gate passed ${short(head)}, but where ${change.label}'s base is on origin couldn't be read again (${after.unread}), so a merge landing while it ran couldn't be ruled out. Not merged; ${after.fix}.`,
			};
		}
		const landsOn = { name: base, at: after.at };
		const passed = ranFor || again("passed");
		if (after.at === before) {
			return {
				passed: head,
				base: landsOn,
				ran: gate,
				...(passed === "" ? {} : { moved: passed }),
			};
		}
		const move = `${base} moved on origin from ${short(before)} to ${short(after.at)} while the merge gate read ${short(head)}`;
		const under = await movedUnder(
			{ cwd, head, base: landsOn, run, was: "the gate read", whole },
			before,
		);
		if (under === undefined) {
			return {
				passed: head,
				base: landsOn,
				ran: gate,
				moved: `${passed === "" ? "" : `${passed} `}${move}, and moved no path the change moves, so the gate's read stands.`,
			};
		}
		if (under.kind === "unread") {
			return {
				refused: `${lead}${move}, and whether it moved a path the change moves couldn't be read: ${under.why}. Not merged; merge again as it stands.`,
			};
		}
		voided.push(`${move}: ${under.why}`);
		if (voided.length === GATE_READS) {
			return {
				refused: `${voided.join(". ")}. So origin's ${base} moved under the change at each of the gate's ${GATE_READS} reads of ${short(head)}, and none is of the pair that would merge. Not merged; merge again as it stands, and the gate reads it against ${base} as it stands then.`,
			};
		}
		before = after.at;
	}
}
