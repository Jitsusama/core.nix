/**
 * A program's own pain, said into the machine's count from inside this
 * package: by a tool that finds a pain no finished call shows, as the
 * hypha tool finds a hypha left open with nobody alive.
 *
 * The pain is kept as the command a unit runs keeps one
 * (`scripts/own-pain.ts met`): by its kind, the program's own name and
 * six fixed words of the program's own, never output passed through,
 * since a session is told them. Where the line makes the pain sore,
 * the move is kept in the mesh's record of strains as well.
 *
 * The name's shape and the marks taken out of the words stand here and
 * in the script both, until the script's door is folded onto this one
 * by the cell that holds it (Q7BIQQ, 17 December).
 *
 * Nothing here throws: no caller's work fails on its count.
 */

import { PROGRAM, PROGRAM_NAMED, painsFolder } from "./kept.ts";
import { type PainKind, signatureWords, signOf } from "./met.ts";
import { countProgramPain, type ProgramSaid } from "./sore.ts";
import { keepPainMove, soreWhy } from "./strained.ts";

/** What a program's own name reads as at its door. */
const PROGRAM_NAME = /^[A-Za-z0-9_.-]{1,60}$/u;

/**
 * What is taken out of a program's words: a quote mark left with no
 * pair, which would end the quoting a session is told them in, and
 * the marks that are no width or turn a line about, which hide what
 * a line says.
 */
const NO_WORD = /[«»`"\u200b-\u200f\u2028-\u202f\u2060-\u2069\ufeff]/gu;

/**
 * The six words a program's pain is kept by, of what it said: made
 * alike again once the marks are out, as a line read back is held to.
 */
function programWords(said: string): string {
	return signatureWords(signatureWords(said).replace(NO_WORD, ""));
}

/** A pain a program says of itself. */
export interface ProgramPain {
	readonly kind: PainKind;
	/** The program's own name, of letters, digits and `. _ -` alone. */
	readonly name: string;
	/** What it would tell a person, of which six words are kept. */
	readonly said: string;
}

/**
 * Keep `pain` at `now` in `folder`, the machine's own by default, and
 * answer what became of it. A name that reads as none, or words that
 * come to nothing, keep no line.
 */
export async function sayProgramPain(
	pain: ProgramPain,
	now: Date = new Date(),
	folder: string = painsFolder(),
): Promise<ProgramSaid> {
	const words = programWords(pain.said);
	if (!PROGRAM_NAME.test(pain.name) || words === "") return { kept: false };
	const tool = `${PROGRAM_NAMED}${pain.name}`;
	const became = await countProgramPain(folder, {
		kind: pain.kind,
		tool,
		words,
		sign: signOf(pain.kind, tool, words),
		at: now.toISOString(),
		session: PROGRAM,
	});
	if (became.sore !== undefined) {
		await keepPainMove(
			became.sore,
			{ moved: "stands", why: soreWhy(became.sore) },
			now.getTime(),
		);
	}
	return became;
}
