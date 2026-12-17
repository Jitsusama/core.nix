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

/** The lines a stand-in reports by: a report at the path it was told, naming each file it was asked of that holds a key's first line. */
export const REPORTS = [
	'for word in "$@"; do',
	'  [ "$last" = --report-path ] && report=$word',
	"  last=$word",
	"done",
	"sep=",
	'printf "[" > "$report"',
	"for file in staged/*; do",
	'  if grep -q "PRIVATE KEY-----" "$file"; then',
	'    printf \'%s{"File":"%s","RuleID":"private-key"}\' "$sep" "$file" >> "$report"',
	"    sep=,",
	"  fi",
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
