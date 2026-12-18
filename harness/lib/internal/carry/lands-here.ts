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
 * it would refuse, and 64 where it was asked wrongly, saying how. A
 * pi-carry from before this form ends 64 too, on a form it doesn't
 * know, with no `lands` line: whoever asks reads any end but a
 * `lands` line as a machine that can't say, and carries as it would
 * have unasked.
 */

import { readSync } from "node:fs";
import type { Exec } from "../../core/exec/index.ts";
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
}

/** One ask of this machine what it would refuse. */
export interface LandsHere {
	readonly exec: Exec;
	readonly home: string;
	/** The folder this machine's scratches lie in. */
	readonly workspaces: string;
	readonly hypha: string;
	readonly session: string;
	/** What it was handed on standard input, whole. */
	readonly handed: string;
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
 * Nothing where it can't be read, which no ask is.
 */
export function handedOn(fd = 0): string {
	const held = Buffer.alloc(ASKED_MOST + 1);
	let got = 0;
	try {
		while (got < held.length) {
			const read = readSync(fd, held, got, held.length - got, null);
			if (read === 0) break;
			got += read;
		}
	} catch {
		return "";
	}
	return held.toString("utf8", 0, got);
}

/**
 * Says what this machine would refuse of the trees `asked` was
 * handed, and answers the code to end with: 0 where none, 1 where
 * any, 64 where the ask was put wrongly.
 */
export async function landsHere(asked: LandsHere): Promise<number> {
	const named = landsAskedOf(asked.handed);
	if ("why" in named) {
		asked.say({ kind: "failed", why: named.why });
		return ASKED_WRONGLY;
	}
	const { exec, home, session } = asked;
	const refusals = await landsRefusals(
		{
			exec,
			home,
			session,
			trees: cutTreeDir(),
			records: treeRecordDir(),
			machine: thisMachine(),
			handover: handoverOf(asked.workspaces, asked.hypha, named.from),
			room: roomShared(),
			fenceFor: arrivalFence,
			// As an arrival asks: a record that can't be read counts as running.
			runsHere: () => runsByRecord(sessionRegistryDir(), session, true),
			now: () => new Date(),
			// Another realm's folder here, or one that can't be told from none.
			manyRealms:
				everyRealmsDir("state", "work").length > 1 ||
				whyRealmsUnlisted("state") !== undefined,
			...asked.here,
		},
		named,
	);
	asked.say({ kind: "lands", refusals });
	return refusals.length === 0 ? 0 : 1;
}
