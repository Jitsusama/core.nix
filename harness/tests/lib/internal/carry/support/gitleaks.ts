/**
 * A stand-in for gitleaks that a case writes, for the tests of what
 * a carry reads for a credential before it goes: a program of a few
 * shell lines, and the lines of one that reports as gitleaks does.
 */

import { join } from "node:path";
import { folder } from "./machines.ts";

const { chmod, mkdir, writeFile } = await import("node:fs/promises");

/** What gitleaks' rules name a private key, written in parts so no reader of this file takes it for one. */
export const KEY = [
	["-----BEGIN", "PRIVATE", "KEY-----"].join(" "),
	"a case's own words, long enough for the rule that reads a key between its two lines",
	["-----END", "PRIVATE", "KEY-----"].join(" "),
	"",
].join("\n");

/**
 * The lines a stand-in reports by, as gitleaks does: a report at
 * the path it was told, naming by the carry's own rule each numbered
 * copy that ends with the line a carry lays there, by a rule of its
 * own each that holds a key's first line, and by another each copy
 * lying under a key store's name. It passes over, in silence, a copy
 * whose first two bytes are an archive's.
 */
export const REPORTS = [
	'for word in "$@"; do',
	'  [ "$last" = --report-path ] && report=$word',
	"  last=$word",
	"done",
	'found() { printf \'%s{"File":"%s","RuleID":"%s"}\' "$sep" "$1" "$2" >> "$report"; sep=,; }',
	"sep=",
	'printf "[" > "$report"',
	"for file in read/staged/*; do",
	'  [ "$(head -c 2 "$file")" = PK ] && continue',
	'  tail -n 1 "$file" | grep -q "^carry-laid-[0-9a-f]*$" && found "$file" carry-laid',
	'  grep -q "PRIVATE KEY-----" "$file" && found "$file" private-key',
	"done",
	"for file in read/named/*/*.p12; do",
	'  [ -e "$file" ] && found "$file" pkcs12-file',
	"done",
	'printf "]" >> "$report"',
];

/** A stand-in for gitleaks that runs `lines`, the folder it lies in, and the folder it writes what it saw in; `made` keeps its folders for removal. */
export async function standIn(made: string[], lines: readonly string[]) {
	const dir = folder(made, "gitleaks");
	const program = join(dir, "gitleaks");
	const saw = join(dir, "saw");
	await mkdir(saw);
	await writeFile(
		program,
		["#!/bin/sh", `saw='${saw}'`, ...lines, ""].join("\n"),
	);
	await chmod(program, 0o755);
	return { program, saw, dir };
}
