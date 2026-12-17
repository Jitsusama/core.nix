/**
 * A sore pain's moves, kept as lines of the mesh's record of strains
 * (`lib/mesh/strain.ts`), so one count of a day reads a pain gone sore
 * beside a cell overloaded and a cell at rest.
 *
 * A pain is a strain of the kind it is, `refused` or `failed`, and of
 * its own signature: `strain/refused/pain-0123456789`. Its moves are
 * three of the record's own: `stands` as it is found sore, `needed`
 * once a send put it, with the cell the send reached, and `unneeded`
 * where a told session's run ended with nothing put, where it said
 * the pain was its own doing, or, marked as held back, where the mesh
 * answered that a hypha holds the pain already. A session told
 * to put it is no `putting` line: the record reads that as a need
 * being sent, and a told session may send none.
 *
 * Nothing reads these lines to decide anything: a pain's mark is what
 * its sessions go by (`sore.ts`), and the record's own readers take
 * only the kinds they keep. A line says the tool or the program and
 * the counts, and none of the words the pain opened with: the pains
 * file keeps those to the account alone, and the record is not made
 * so.
 *
 * Nothing here throws: a line that can't be kept is lost, and the
 * mark still says what became of the pain.
 */

import {
	keepStrain,
	type StrainLine,
	strainTime,
	strainWhy,
} from "../../mesh/strain.ts";
import { stateDir } from "../paths.ts";
import { PROGRAM_NAMED } from "./kept.ts";
import type { PainKind } from "./met.ts";
import type { Sore } from "./sore.ts";

/** A pain, as far as its strain is named by it. */
export interface Strained {
	readonly kind: PainKind;
	readonly sign: string;
}

/** The strain a sore pain is kept and known again by. */
export function painStrain(pain: Strained): string {
	return `strain/${pain.kind}/${pain.sign}`;
}

/** What `sore` is, in the few words a `stands` line says why in. */
export function soreWhy(sore: Sore): string {
	const times = `${sore.met} times in a day`;
	if (sore.counted === true) {
		return `the program ${sore.tool.slice(PROGRAM_NAMED.length)} counted one pain of its own to its own bar`;
	}
	return sore.program === true
		? `the program ${sore.tool.slice(PROGRAM_NAMED.length)} said one pain of its own ${times}`
		: `${sore.tool} ${sore.kind} the same way ${times}, in ${sore.sessions} sessions`;
}

/**
 * Keep one move of `pain` in the record under `dir`, the mesh's own
 * folder where none is given, at `now`.
 */
export async function keepPainMove(
	pain: Strained,
	move: Pick<StrainLine, "moved" | "why" | "took" | "held">,
	now: number = Date.now(),
	dir: string = stateDir("mesh-workflow"),
): Promise<void> {
	try {
		await keepStrain(dir, now, {
			at: strainTime(now),
			strain: painStrain(pain),
			moved: move.moved,
			...(move.took !== undefined && { took: move.took }),
			...(move.why !== undefined && { why: strainWhy(move.why) }),
			...(move.held === true && { held: move.held }),
		});
	} catch {
		// A mesh folder that isn't there or won't take a write: the line is
		// lost, as the comment above says.
	}
}
