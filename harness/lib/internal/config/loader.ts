/**
 * Shared loader for the single package configuration file.
 */

import {
	closeSync,
	constants,
	fstatSync,
	openSync,
	readFileSync,
} from "node:fs";
import { open } from "node:fs/promises";
import { packageConfigPath } from "../paths.ts";
import { isRecord } from "../record.ts";

/** Configuration version written by a fresh, empty config. */
const EMPTY_CONFIG: PackageConfig = { version: 1, sections: {} };

/** The root's keys that are read. */
const ROOT_KEYS = new Set(["version", "sections"]);

/**
 * How the file is opened: to read, and without waiting. A pipe laid
 * where a config goes opens at once so, where a plain open would wait
 * for its writer, and what opened is asked what it is before a byte is
 * read, so nothing that has no end is read to its end.
 */
const WITHOUT_WAITING = constants.O_RDONLY | constants.O_NONBLOCK;

/**
 * Whether an open that wouldn't wait ended on a lease: one held on the
 * file, which only a plain file takes and any process of its owner's
 * may hold, ends that open at once for as long as it is held. The file
 * is then opened waiting, as every read of it was before one went
 * without, and the system lets that through once the lease is given up
 * or its time runs out (45 seconds as Linux ships). Failing there
 * instead would load a held lease as a config that can't be read,
 * which readers that fall back to their defaults would take for one
 * that names nothing.
 */
const leased = (error: unknown): boolean =>
	isNodeError(error) && error.code === "EAGAIN";

/** The validated package configuration envelope. */
export interface PackageConfig {
	version: number;
	sections: Record<string, unknown>;
}

/**
 * An extension's parser for its own section. It must treat
 * `undefined` as "section absent, use defaults" and return ok.
 */
export type SectionParse<T> = (
	value: unknown,
) => { ok: true; value: T } | { ok: false; error: string };

/**
 * Result of loading the package configuration file. `strays` names the
 * root's keys nothing reads, as written, where it holds any: a section
 * written beside `sections` rather than in it is dropped, and a reader
 * for whom a dropped section is not the same as an absent one can tell.
 * `strayValues` holds what each was given, by its name, for a reader
 * that says a dropped section only where it holds what the reader
 * looks for.
 */
export type ConfigLoadResult =
	| {
			ok: true;
			path: string;
			config: PackageConfig;
			strays?: readonly string[];
			strayValues?: Readonly<Record<string, unknown>>;
	  }
	| {
			ok: false;
			path: string;
			error: string;
			/**
			 * Which step failed: opening the file, reading it as JSON, or
			 * its root's shape; a file holding nothing, or blanks alone,
			 * is told apart from one that isn't JSON, and what opened but
			 * is no plain file (`kind`) from what didn't. For a reader that
			 * says how in words of its own. `error` never quotes the file:
			 * it is said where a model reads it, and a config may hold a
			 * command's words.
			 */
			how?: "read" | "kind" | "empty" | "parse" | "envelope";
			/** The system's code where opening failed, such as `EACCES`. */
			code?: string;
	  };

/** Load and validate the package configuration file. */
export async function loadPackageConfig(
	path: string = packageConfigPath(),
): Promise<ConfigLoadResult> {
	let text: string | undefined;
	try {
		const file = await open(path, WITHOUT_WAITING).catch((error) => {
			if (!leased(error)) throw error;
			return open(path, constants.O_RDONLY);
		});
		try {
			if ((await file.stat()).isFile()) text = await file.readFile("utf8");
		} finally {
			await file.close();
		}
	} catch (error) {
		return unopened(path, error);
	}
	return text === undefined ? notPlain(path) : configIn(text, path);
}

/**
 * The same file read at once, for a caller that can't wait: the fence
 * is laid by code that answers in one step, and reads what its machine
 * hides of its own each time it lays one.
 */
export function loadPackageConfigSync(
	path: string = packageConfigPath(),
): ConfigLoadResult {
	let text: string | undefined;
	try {
		const file = openedAtOnce(path);
		try {
			if (fstatSync(file).isFile()) text = readFileSync(file, "utf8");
		} finally {
			closeSync(file);
		}
	} catch (error) {
		return unopened(path, error);
	}
	return text === undefined ? notPlain(path) : configIn(text, path);
}

/** The file opened in one step: without waiting, or waiting out a lease. */
function openedAtOnce(path: string): number {
	try {
		return openSync(path, WITHOUT_WAITING);
	} catch (error) {
		if (!leased(error)) throw error;
		return openSync(path, constants.O_RDONLY);
	}
}

/** What a pipe, a folder or a device where the file goes loads as. */
function notPlain(path: string): ConfigLoadResult {
	return {
		ok: false,
		path,
		error: `Could not read package config at ${path}: it isn't a plain file`,
		how: "kind",
	};
}

/** What a file that couldn't be opened loads as: empty where none is there. */
function unopened(path: string, error: unknown): ConfigLoadResult {
	if (isNodeError(error) && error.code === "ENOENT") {
		return { ok: true, path, config: { ...EMPTY_CONFIG } };
	}
	return {
		ok: false,
		path,
		error: `Could not read package config at ${path}: ${errorMessage(error)}`,
		how: "read",
		...(isNodeError(error) && typeof error.code === "string"
			? { code: error.code }
			: {}),
	};
}

/** The config `text` holds, as the file at `path` said it. */
function configIn(text: string, path: string): ConfigLoadResult {
	if (text.trim() === "") {
		return {
			ok: false,
			path,
			error: `Could not parse package config at ${path}: it holds nothing, where a config that names nothing holds {}`,
			how: "empty",
		};
	}
	let parsed: unknown;
	try {
		parsed = JSON.parse(text);
	} catch (error) {
		return {
			ok: false,
			path,
			error: `Could not parse package config at ${path}: it isn't JSON${whereGaveUp(error)}`,
			how: "parse",
		};
	}
	const envelope = validateEnvelope(parsed);
	if (!envelope.ok) {
		return {
			ok: false,
			path,
			error: `Invalid package config at ${path}: ${envelope.error}`,
			how: "envelope",
		};
	}
	const root = isRecord(parsed) ? parsed : {};
	const strays = Object.keys(root).filter((key) => !ROOT_KEYS.has(key));
	if (strays.length === 0) {
		return { ok: true, path, config: envelope.config };
	}
	const strayValues = Object.fromEntries(strays.map((key) => [key, root[key]]));
	return { ok: true, path, config: envelope.config, strays, strayValues };
}

/**
 * Validate the on-disk shape into a {@link PackageConfig}. The
 * root must be an object, `sections` must be an object when
 * present, and `version` defaults to the current version when
 * absent so a hand-written file need not spell it out.
 */
function validateEnvelope(
	value: unknown,
): { ok: true; config: PackageConfig } | { ok: false; error: string } {
	if (!isRecord(value)) {
		return { ok: false, error: "root must be an object" };
	}
	if (value.version !== undefined && typeof value.version !== "number") {
		return { ok: false, error: "version must be a number" };
	}
	if (value.sections !== undefined && !isRecord(value.sections)) {
		return { ok: false, error: "sections must be an object" };
	}
	return {
		ok: true,
		config: {
			version: value.version ?? EMPTY_CONFIG.version,
			sections: value.sections ?? {},
		},
	};
}

/**
 * Read one extension's section through its own parser. A valid
 * section parses to its value; a missing or invalid section
 * falls back to the parser's defaults (the value it returns for
 * `undefined`), with an invalid section also surfacing a warning
 * so one extension's bad config never throws or poisons another.
 */
export function getSection<T>(
	config: PackageConfig,
	slug: string,
	parse: SectionParse<T>,
): { value: T; warning?: string } {
	const raw = config.sections[slug];
	const result = parse(raw);
	if (result.ok) return { value: result.value };
	const defaults = parse(undefined);
	if (!defaults.ok) {
		// A parser that cannot produce defaults from `undefined`
		// breaks its contract; surface both errors rather than
		// guessing a value.
		throw new Error(
			`Section parser for "${slug}" rejected its own defaults: ${defaults.error} (after: ${result.error})`,
		);
	}
	return { value: defaults.value, warning: result.error };
}

function isNodeError(error: unknown): error is NodeJS.ErrnoException {
	return error instanceof Error && "code" in error;
}

function errorMessage(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/**
 * What a config that isn't JSON is told where its parser names no
 * place: who finds it, and why not another, since a reader's own
 * words, which would show it, quote the file. It says the finding
 * is the person's, as the words are read by a model too, which
 * would run the reader itself.
 */
const NO_PLACE =
	", at a place its parser doesn't name; a JSON reader's words would quote the file, so finding it is for the person to do";

/**
 * What V8's parser says, whole, of a file that ends where a value
 * goes; one that ends elsewhere is given its end as line and column.
 */
const CUT_SHORT = "Unexpected end of JSON input";

/**
 * Where JSON's own parser gave up on a config, where its message
 * says: the line and column alone, never the message, which may
 * quote the file. They are read from the message's end, where the
 * parser puts its own, so a file whose text spells a place and is
 * quoted isn't read for one. A message that quotes the file names no
 * place, and neither does {@link CUT_SHORT}, which is told in fixed
 * words of its own.
 */
function whereGaveUp(error: unknown): string {
	const said = errorMessage(error);
	if (said === CUT_SHORT) return ", since the file ends before its JSON does";
	const at = /\(line (\d+) column (\d+)\)$/u.exec(said);
	return at ? `, by line ${at[1]} column ${at[2]}` : NO_PLACE;
}
