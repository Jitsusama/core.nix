/**
 * `pi-carry lands` on this machine: what it would refuse of a
 * session's trees ([`lands.ts`](lands.ts)), by this machine's own
 * home, records, room and fence, said as one line, and the code the
 * program ends with.
 *
 * The node of the machine a session would land on runs it, handed
 * the session's trees on standard input by the node of the machine
 * it would leave, before that session quits. It ends 0 with an empty
 * list where it would refuse none, 1 with a sentence for each tree
 * it would refuse, and 64 where it was asked wrongly or couldn't
 * read what it was handed, saying how. A pi-carry from before this
 * form ends 64 too, on a form it doesn't know, with no `lands` line:
 * whoever asks reads any end but a `lands` line as a machine that
 * can't say, and carries as it would have unasked.
 *
 * Its line counts the trees it could tell nothing of, so an empty
 * list with a count of none is a look that found nothing to refuse,
 * and an empty list with a count is no yes for the trees counted.
 *
 * It must be started as an arrival is, as the same account with the
 * same environment: this machine's home, its records and the realms
 * it counts are read as the account that runs it has them. That the
 * session named is one the asker may ask of is the node's to hold,
 * which names it; nothing here can tell.
 *
 * It holds itself to a time of its own ({@link ASK_WITHIN_MS}), each
 * git to less, and says nothing of a tree it reaches after. Reading
 * what it is handed is not in that time: it waits until whoever
 * hands it closes its end.
 */

import { readSync } from "node:fs";
import { type Exec, spawnExec } from "../../core/exec/index.ts";
import { thisMachine } from "../machine/machine.ts";
import { everyRealmsDir, whyRealmsUnlisted } from "../paths.ts";
import { sessionRegistryDir } from "../quest/sessions/loaded.ts";
import { roomShared } from "../room/place.ts";
import { cutTreeDir, treeRecordDir } from "../work-records.ts";
import { arrivalFence } from "./arrival-fence.ts";
import { handoverOf } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import {
	ASKED_MOST,
	type Landing,
	landsAskedOf,
	landsRefusals,
} from "./lands.ts";
import { runsByRecord } from "./quest-here.ts";

/** What a machine asked says: each refusal its arrival would make, none where it would make none. */
export interface LandsLine {
	readonly kind: "lands";
	readonly refusals: readonly string[];
	/** How many of the trees asked of it could tell nothing of. */
	readonly unjudged: number;
}

/** How long an ask reads this machine before it says nothing of the trees left: under the ten seconds its asker gives it. */
export const ASK_WITHIN_MS = 8000;

/** How long one git of an ask may run before it is ended: a status of a large tree read cold takes seconds, and one that takes longer is not waited out. */
export const ASK_GIT_WITHIN_MS = 4000;

/**
 * The exec an ask reads this machine through: each command ended at
 * its time, git told in the environment besides, for a git another
 * git starts, to fetch nothing it lacks and take no lock.
 */
export function askExec(): Exec {
	return spawnExec({
		env: { LC_ALL: "C", GIT_NO_LAZY_FETCH: "1", GIT_OPTIONAL_LOCKS: "0" },
		timeoutMs: ASK_GIT_WITHIN_MS,
	});
}

/** Standard input that couldn't be read, and the system's word for why. */
export interface Unhanded {
	readonly fault: string;
}

/** One ask of this machine what it would refuse. */
export interface LandsHere {
	readonly exec: Exec;
	readonly home: string;
	/** The folder this machine's scratches lie in. */
	readonly workspaces: string;
	readonly hypha: string;
	readonly session: string;
	/** What it was handed on standard input, whole, or why that couldn't be read. */
	readonly handed: string | Unhanded;
	readonly say: (
		line: LandsLine | { readonly kind: "failed"; readonly why: string },
	) => void;
	/** This machine as an arrival is handed it; left out, as the machine itself says. */
	readonly here?: Partial<Landing>;
}

/**
 * What the program was handed on the file `fd`, its standard input:
 * read to its end, or to one byte past the most an ask may hold,
 * which is then refused as too long without the rest being read.
 * Where it can't be read, the system's word for why, whatever was
 * read before: an ask cut short is no ask.
 */
export function handedOn(fd = 0): string | Unhanded {
	const held = Buffer.alloc(ASKED_MOST + 1);
	let got = 0;
	try {
		while (got < held.length) {
			const read = readSync(fd, held, got, held.length - got, null);
			if (read === 0) break;
			got += read;
		}
	} catch (error) {
		const { code } = error as NodeJS.ErrnoException;
		return { fault: code ?? "unknown" };
	}
	return held.toString("utf8", 0, got);
}

/**
 * Says what this machine would refuse of the trees `asked` was
 * handed, and answers the code to end with: 0 where none, 1 where
 * any, 64 where the ask was put wrongly.
 */
export async function landsHere(asked: LandsHere): Promise<number> {
	if (typeof asked.handed !== "string") {
		const why = `pi-carry's standard input couldn't be read (${asked.handed.fault}), so no tree was looked at: hand the ask again on a pipe that is open to read.`;
		asked.say({ kind: "failed", why });
		return ASKED_WRONGLY;
	}
	const named = landsAskedOf(asked.handed);
	if ("why" in named) {
		asked.say({ kind: "failed", why: named.why });
		return ASKED_WRONGLY;
	}
	const { exec, home, session } = asked;
	const machine = asked.here?.machine ?? thisMachine();
	const { refusals, unjudged } = await landsRefusals(
		{
			exec,
			home,
			session,
			trees: cutTreeDir(),
			records: treeRecordDir(),
			machine,
			handover: handoverOf(asked.workspaces, asked.hypha, named.from),
			// Where this machine writes its own carries of the hypha, as its
			// arrival is handed it (scripts/pi-carry-run.ts).
			leftFrom: handoverOf(asked.workspaces, asked.hypha, machine),
			room: roomShared(),
			fenceFor: arrivalFence,
			// As an arrival asks: a record that can't be read counts as running.
			runsHere: () => runsByRecord(sessionRegistryDir(), session, true),
			now: () => new Date(),
			until: Date.now() + ASK_WITHIN_MS,
			// Another realm's folder here, or one that can't be told from none.
			manyRealms:
				everyRealmsDir("state", "work").length > 1 ||
				whyRealmsUnlisted("state") !== undefined,
			...asked.here,
		},
		named,
	);
	asked.say({ kind: "lands", refusals, unjudged });
	return refusals.length === 0 ? 0 : 1;
}
