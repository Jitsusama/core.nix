/**
 * The programs a machine's nest runs, as its config tells them:
 *
 *     "sections": { "workplace": { "nestPrograms": [
 *       { "bin": "NAME" },
 *       { "bin": "NAME", "numbered": "WORD" }
 *     ] } }
 *
 * The package holds no program's name. The fence's nest
 * (`../fence/fence-nest.ts`) runs a program outside the fence's
 * Landlock, where a sandbox of its own can be made, and which programs
 * need that is a fact of where the machine works: its build program,
 * its tests' runner. The machine names them here, each by its name in
 * the `bin` of a store path, and a row's `numbered` holds it to a store
 * path whose name has that word with a number after it, as the pieces
 * of a suite split in parts are named.
 *
 * It only narrows. Whether a machine has a nest at all is its owner's
 * to say, in the grants file only root writes
 * (`../sandbox/machine-grants.ts`); this list says which of the store's
 * programs that nest runs, and a machine that names none runs none
 * there. A name is a plain word and never a pattern, so no row reaches
 * past the one program it names.
 *
 * It is settled as the section's other keys are (`workplace.ts`): on
 * its own, a key spelt another way refused rather than passed over, and
 * a section written beside `sections` told apart from none. The fence
 * takes it from the home folder's own config alone, which no fenced
 * command writes (`own-config.ts`). A list that can't be read names no
 * program, and the nest says why to whoever asks it to run one.
 */

import { homedir } from "node:os";
import type { ConfigLoadResult } from "../config/loader.ts";
import { isRecord } from "../record.ts";
import { ownConfig } from "./own-config.ts";
import type { KeyRead, KeyUnread, SettledKey } from "./workplace.ts";
import { meant, settledOne, whyKeyUnread } from "./workplace.ts";

/** One program a machine's nest runs. */
export interface NestProgram {
	/** Its name in the `bin` of a store path. */
	readonly bin: string;
	/** A word the store path's name holds, a number after it. */
	readonly numbered?: string;
}

/** The key the programs are told by. */
const KEY = "nestPrograms";

/** How many programs a machine names at most. */
const MOST_PROGRAMS = 8;

/**
 * A program's name, or the word a store path is named by: letters,
 * digits, dots, hyphens and underscores, led by a letter or digit, at
 * most 64 long. Nothing that parts a path or means something to a
 * pattern but the dot, which is taken as a dot.
 */
const NAME = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u;

/** The shape in words, as every sentence about it says. */
const NEST_PROGRAMS_RULE = `a list of at most ${MOST_PROGRAMS} rows, no two alike, each holding bin, a program's name of 1 to 64 letters, digits, dots, hyphens and underscores led by a letter or digit, and at most numbered, a word of the same shape`;

/** Whether `value` is a name in the shape read. */
function isName(value: unknown): value is string {
	return typeof value === "string" && NAME.test(value);
}

/** One row as it is written, or nothing where it isn't in the shape read. */
function programIn(row: unknown): NestProgram | undefined {
	if (!isRecord(row)) return undefined;
	const unknown = Object.keys(row).some(
		(key) => key !== "bin" && key !== "numbered",
	);
	const { bin, numbered } = row;
	if (unknown || !isName(bin)) return undefined;
	if (numbered === undefined) return { bin };
	return isName(numbered) ? { bin, numbered } : undefined;
}

/** A row as one word, so two alike are told apart from two that differ. */
function rowKey(program: NestProgram): string {
	return `${program.bin}/${program.numbered ?? ""}`;
}

/**
 * `nestPrograms` as `section` tells it, untold where it names none.
 * The key cut short or in the singular is the likeliest slip, and is
 * refused with the spellings `meant` knows: a list under either would
 * otherwise name no program here and say nothing.
 */
function nestProgramsIn(
	section: Record<string, unknown>,
): KeyRead<readonly NestProgram[]> {
	const slipped = (key: string) =>
		meant(KEY, key) ||
		key === "nest" ||
		key === "nestProgram" ||
		meant("nestProgram", key);
	if (Object.keys(section).some(slipped)) return { ok: false };
	const { nestPrograms } = section;
	if (nestPrograms === undefined) return { ok: true, value: undefined };
	if (!Array.isArray(nestPrograms) || nestPrograms.length > MOST_PROGRAMS) {
		return { ok: false };
	}
	const programs = nestPrograms.map(programIn);
	const told = programs.filter((program) => program !== undefined);
	return told.length === programs.length &&
		new Set(told.map(rowKey)).size === told.length
		? { ok: true, value: told }
		: { ok: false };
}

/** The programs `loaded` settles: told, untold, or unread and how. */
export function settledNestPrograms(
	loaded: ConfigLoadResult,
): SettledKey<readonly NestProgram[]> {
	return settledOne(loaded, nestProgramsIn);
}

/**
 * The programs the machine whose home is `home` names for its nest, as
 * its own config settles them.
 */
export function toldNestPrograms(
	home: string = homedir(),
): SettledKey<readonly NestProgram[]> {
	return settledNestPrograms(ownConfig(home));
}

/**
 * Why the config left its nest's programs unread, in fixed words a
 * model may read: what failed and what would mend it, with nothing of
 * the config's own text. `config` is what the file is called, where it
 * isn't the machine's own.
 */
export function whyNoNestPrograms(how: KeyUnread, config?: string): string {
	return whyKeyUnread(how, KEY, NEST_PROGRAMS_RULE, config);
}

/** A store path's own name: its hash, a dash, then what it is called. */
const HASHED = "[0-9a-z]{32}-";

/** A name as a pattern takes it: its dots as dots. */
function literal(name: string): string {
	return name.replaceAll(".", "\\.");
}

/**
 * Where `program` lies in the store, as a path from the store's own
 * folder is held to: its name in the `bin` of one store path, that
 * path named by its word and a number where it tells one.
 */
export function storeShape(program: NestProgram): RegExp {
	const path =
		program.numbered === undefined
			? `${HASHED}[^/]+`
			: `${HASHED}[^/]*${literal(program.numbered)}[0-9]+[^/]*`;
	return new RegExp(`^${path}/bin/${literal(program.bin)}$`, "u");
}

/** One program as a refusal says it. */
function named(program: NestProgram): string {
	return program.numbered === undefined
		? program.bin
		: `the ${program.bin} of a store path named ${program.numbered} and a number`;
}

/**
 * The programs as a refusal a model reads says them: each by its
 * name, or that the machine names none it could read.
 */
export function nestProgramsNamed(programs: readonly NestProgram[]): string {
	return programs.length === 0
		? `no program, since this machine's config names it none that could be read (${KEY} in its workplace section)`
		: `only ${programs.map(named).join(" or ")}`;
}

/** What parts a program's name from its word, in one word of a command. */
const PARTED_BY = "@";

/** A program as one word of a command: its name, then its word if it has one. */
export function nestProgramWord(program: NestProgram): string {
	return program.numbered === undefined
		? program.bin
		: `${program.bin}${PARTED_BY}${program.numbered}`;
}

/** The program one word of a command names, or nothing where it names none. */
export function nestProgramOf(word: string): NestProgram | undefined {
	const [bin, numbered, ...more] = word.split(PARTED_BY);
	if (more.length > 0 || !isName(bin)) return undefined;
	if (numbered === undefined) return { bin };
	return isName(numbered) ? { bin, numbered } : undefined;
}
