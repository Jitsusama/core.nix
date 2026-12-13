/**
 * Shared loader for the single package configuration file.
 */

import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { packageConfigPath } from "../paths.ts";
import { isRecord } from "../record.ts";

/** Configuration version written by a fresh, empty config. */
const EMPTY_CONFIG: PackageConfig = { version: 1, sections: {} };

/** The root's keys that are read. */
const ROOT_KEYS = new Set(["version", "sections"]);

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
			 * is told apart from one that isn't JSON. For a reader that
			 * says how in words of its own, since `error` may quote the
			 * file.
			 */
			how?: "read" | "empty" | "parse" | "envelope";
			/** The system's code where opening failed, such as `EACCES`. */
			code?: string;
	  };

/** Load and validate the package configuration file. */
export async function loadPackageConfig(
	path: string = packageConfigPath(),
): Promise<ConfigLoadResult> {
	let text: string;
	try {
		text = await readFile(path, "utf8");
	} catch (error) {
		return unopened(path, error);
	}
	return configIn(text, path);
}

/**
 * The same file read at once, for a caller that can't wait: the fence
 * is laid by code that answers in one step, and reads what its machine
 * hides of its own each time it lays one.
 */
export function loadPackageConfigSync(
	path: string = packageConfigPath(),
): ConfigLoadResult {
	let text: string;
	try {
		text = readFileSync(path, "utf8");
	} catch (error) {
		return unopened(path, error);
	}
	return configIn(text, path);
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
			error: `Could not parse package config at ${path}: ${errorMessage(error)}`,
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
