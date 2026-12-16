/**
 * A sore pain's moves, kept as lines of the mesh's record of strains
 * (`lib/mesh/strain.ts`), so one count of a day reads a pain gone sore
 * beside a cell overloaded and a cell at rest.
 *
 * A pain is a strain of the kind it is, `refused` or `failed`, and of
 * its own signature: `strain/refused/pain-0123456789`. Its moves are
 * the record's own: `stands` as it is found sore, `putting` as a
 * session is told to put it, `needed` once a send put it, with the
 * cell the send reached, and `unneeded` where the told session's run
 * ended with nothing put. Nothing reads these lines to decide
 * anything: a pain's mark is what its sessions go by (`sore.ts`), and
 * the record's own readers take only the kinds they keep.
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
	return sore.program === true
		? `the program ${sore.tool} said «${sore.words}» ${times}`
		: `${sore.tool} ${sore.kind} «${sore.words}» ${times}, in ${sore.sessions} sessions`;
}

/**
 * Keep one move of `pain` in the record under `dir`, the mesh's own
 * folder where none is given, at `now`.
 */
export async function keepPainMove(
	pain: Strained,
	move: Pick<StrainLine, "moved" | "why" | "took">,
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
		});
	} catch {
		// A mesh folder that isn't there or won't take a write: the line is
		// lost, as the comment above says.
	}
}
