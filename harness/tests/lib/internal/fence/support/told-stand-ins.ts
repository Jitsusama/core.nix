/**
 * Stand-ins for bubblewrap and landrun that write down what they were
 * told and what they were started with, so a test of the agent fence's
 * text (`fencedCommand`) reads which variables reach a command, which
 * words reach a command line and which variables either program itself
 * holds, on a machine that can make no namespace. landrun's is the tests'
 * shared script under `tests/support`, which a test imports and
 * names here, since only a test may import a script.
 */

import { spawnSync } from "node:child_process";
import {
	chmodSync,
	copyFileSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect } from "vitest";
import { fencedCommand } from "../../../../../lib/internal/fence/fence-command.ts";

/** The two stand-ins a test holds, and what it asks of them. */
export interface ToldStandIns {
	/** The stand-in for bubblewrap, by its path. */
	readonly bwrap: string;
	/** The stand-in for landrun, by its path. */
	readonly landrun: string;
	/** What the stand-in `name` was told last, a word a line. */
	told(name: "bwrap" | "landrun"): string[];
	/** The environment the stand-in `name` was last started with, as `env` prints it. */
	held(name: "bwrap" | "landrun"): string;
	/**
	 * What `script` prints run as a fenced command handed `passed`, in a
	 * shell exporting `outside`, the fence told to withhold `withheld`.
	 */
	fenced(
		script: string,
		passed?: Readonly<Record<string, string>>,
		outside?: Readonly<Record<string, string>>,
		withheld?: readonly string[],
	): string;
	/** Take the stand-ins away. */
	gone(): void;
}

/**
 * A stand-in named `name` under `base` that writes its arguments to
 * `<name>.said` and its environment to `<name>.held`, then runs `then`
 * with them.
 */
function standIn(
	base: string,
	name: "bwrap" | "landrun",
	then: string,
): string {
	const path = join(base, name);
	writeFileSync(
		path,
		[
			"#!/usr/bin/env bash",
			`printf '%s\\n' "$@" > ${join(base, `${name}.said`)}`,
			`env > ${join(base, `${name}.held`)}`,
			then,
		].join("\n"),
	);
	chmodSync(path, 0o755);
	return path;
}

/**
 * Stand-ins laid in a temporary folder of their own, named with
 * `prefix`. bubblewrap's runs what follows the first `--`; landrun's
 * hands on to a copy of `landrunStandIn`, which gives the command only
 * what each `--env` names, as landrun does, so a variable it isn't
 * told never arrives.
 */
export function toldStandIns(
	prefix: string,
	landrunStandIn: URL,
): ToldStandIns {
	const base = mkdtempSync(join(tmpdir(), prefix));
	const kept = join(base, "landrun-kept");
	copyFileSync(fileURLToPath(landrunStandIn), kept);
	chmodSync(kept, 0o755);
	const bwrap = standIn(
		base,
		"bwrap",
		'while [ "$#" -gt 0 ] && [ "$1" != -- ]; do shift; done; shift; exec "$@"',
	);
	const landrun = standIn(base, "landrun", `exec ${kept} "$@"`);
	return {
		bwrap,
		landrun,
		told: (name) =>
			readFileSync(join(base, `${name}.said`), "utf8").split("\n"),
		held: (name) => readFileSync(join(base, `${name}.held`), "utf8"),
		fenced: (script, passed = {}, outside = {}, withheld = []) => {
			const text = fencedCommand(script, {
				bwrap,
				landrun,
				args: [],
				rules: [],
				passed,
				withheld,
			});
			const ran = spawnSync("bash", ["-c", text], {
				encoding: "utf8",
				env: { PATH: process.env.PATH ?? "", ...outside },
			});
			expect(ran.status, ran.stderr).toBe(0);
			return ran.stdout;
		},
		gone: () => rmSync(base, { recursive: true, force: true }),
	};
}
