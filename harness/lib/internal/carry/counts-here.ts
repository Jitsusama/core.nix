/**
 * `pi-carry counts <hypha> --session <id> --from <machine>` on the
 * machine a session landed on: what stands in the scratch of each
 * part its carry from that machine brought, counted
 * (scratch-part-counted.ts).
 *
 * The landing's node asks it by itself, as the sessions' account in
 * no fence, and hands what it says to the node of the machine left,
 * which holds it against that machine's own parts before one goes
 * (settle-parts-spent.ts). So what it says is made outside the
 * fence: it looks at each path itself and opens no file, and the
 * two things it reads that a fenced command can write, the carry's
 * done file and the list of paths a laying kept of each part, only
 * choose which paths it looks at.
 *
 * It says a `counts` line for each part the done file names, in its
 * order, and a `counted` line last (exit 0). A part no list is kept
 * of, as one laid by a harness from before this, is said with no
 * entry counted, which is no part's count, so that part stays on
 * the machine left. It says one `failed` line and no count where
 * the carry isn't here or went in no parts (exit 1), or where it
 * was asked wrongly (exit 64).
 */

import { realpathSync } from "node:fs";
import { join } from "node:path";
import { isMachineName } from "../machine/machine.ts";
import { isHyphaId } from "../quest/creation/id.ts";
import { questWorkspacesRoot } from "../quest/workspace/workspace-root.ts";
import { carryOf } from "./arrival-holds.ts";
import { doneFileOf, HANDOVER, readHandover } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { messageOf } from "./message.ts";
import {
	countedOf,
	type PartCounted,
	pathsKept,
	pathsNameOf,
	standingIn,
} from "./scratch-part-counted.ts";
import { partsNamedIn } from "./scratch-parts.ts";
import { recordNameOf } from "./scratch-parts-record.ts";

/** A session's id as a done file's name may hold it. */
const SESSION_ID = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

const HOW =
	"Say whose parts to count here and which machine they left, alone: pi-carry counts <hypha> --session <id> --from <machine>.";

/** One line `pi-carry counts` says. */
export type CountsLine =
	| ({ readonly kind: "counts" } & PartCounted)
	| {
			readonly kind: "counted";
			readonly session: string;
			readonly from: string;
			readonly carry: string;
			readonly parts: number;
	  }
	| { readonly kind: "failed"; readonly why: string };

/** Whose parts are counted, and where this machine keeps scratches. */
export interface CountsAsked {
	readonly workspaces: string;
	readonly hypha: string;
	readonly session: string;
	/** The machine the session left. */
	readonly from: string;
}

/**
 * What stands in the scratch of each part `asked`'s carry brought,
 * as the lines said of it, or why none is counted.
 */
export function countsOf(
	asked: CountsAsked,
): readonly CountsLine[] | { readonly why: string } {
	const { workspaces, hypha, session, from } = asked;
	const scratch = join(workspaces, hypha);
	const done = readHandover(doneFileOf(join(scratch, HANDOVER, from), session));
	const carry = carryOf(done?.at);
	if (done === undefined || done.session !== session || carry === undefined) {
		return {
			why: `This machine holds no done file of session ${session} that ${from} wrote in hypha ${hypha}'s handover, so no carry of it from there landed here to count.`,
		};
	}
	const parts = partsNamedIn(done);
	const record = recordNameOf(session, from, "parts");
	if (typeof parts !== "object" || record === undefined) {
		return {
			why: "That carry's done file names no parts the scratch went in, as a carry writes them, so there is none to count.",
		};
	}
	const top = realpathSync(scratch);
	const lines: CountsLine[] = parts.map(({ file }) => {
		const name = pathsNameOf(record, file);
		const paths = pathsKept(scratch, name, { carry, file }) ?? [];
		return { kind: "counts", ...countedOf(file, standingIn(top, paths)) };
	});
	return [
		...lines,
		{ kind: "counted", session, from, carry, parts: parts.length },
	];
}

/**
 * Answers `pi-carry counts` as `positionals` and `values` ask it,
 * saying each line through `say`; answers what to exit with.
 * Whatever is thrown on the way is said as a `failed` line, so a
 * node that asked is never left with none.
 */
export function countsAnswered(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
	say: (line: CountsLine) => void,
	workspaces: string,
): number {
	const [, hypha, ...more] = positionals;
	const { session, from, ...others } = values;
	const flagged = Object.values(others).some((one) => one !== undefined);
	if (
		hypha === undefined ||
		more.length > 0 ||
		flagged ||
		!isHyphaId(hypha) ||
		session === undefined ||
		!SESSION_ID.test(session) ||
		from === undefined ||
		!isMachineName(from)
	) {
		say({ kind: "failed", why: HOW });
		return ASKED_WRONGLY;
	}
	try {
		const counted = countsOf({ workspaces, hypha, session, from });
		if ("why" in counted) {
			say({ kind: "failed", why: counted.why });
			return 1;
		}
		for (const line of counted) say(line);
		return 0;
	} catch (error) {
		say({
			kind: "failed",
			why: `The count stopped before it was done: ${messageOf(error)}`,
		});
		return 1;
	}
}

/**
 * Answers `pi-carry counts` and exits; nothing where another form
 * was asked.
 */
export function countsAsked(
	positionals: readonly string[],
	values: Readonly<Record<string, string | undefined>>,
): void {
	if (positionals[0] !== "counts") return;
	const say = (line: CountsLine) =>
		process.stdout.write(`${JSON.stringify(line)}\n`);
	process.exit(countsAnswered(positionals, values, say, questWorkspacesRoot()));
}
