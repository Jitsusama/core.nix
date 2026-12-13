/**
 * One script of the package's runs ssh itself, and it is named.
 *
 * docs/testing.md says no script here sends a check to a host a session
 * names. That held by a guard of some thirty cases while a script did
 * send one; with that script gone it is a sentence, and a sentence
 * nothing holds goes stale the day a script reaches another machine
 * again. So the scripts that run ssh, scp, sftp or rsync are counted
 * here: `scripts/host-send-runtime.sh` alone, which sends store paths,
 * not a check, to the lenders nix-offload's store files name. A second
 * one fails this until it is named here and in that page, with what it
 * sends and to whom.
 *
 * Only a script's own call is read. One that runs a command another
 * program gives it, as `scripts/carried-join.ts` runs the join its node
 * hands it, is not found here, nor is nix-offload or git reaching a
 * machine by a road of its own. The stand-ins under `scripts/ssh-guard/`
 * are named for the programs they stand before and are passed by.
 *
 * It runs under a full `pnpm test` and the merge gate, which run
 * tests/package whole; `pnpm check` runs it only when a change reaches
 * it, as one to the named script does, imported for that.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import "../../../scripts/host-send-runtime.sh";
import { packageFiles } from "./package-files.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The scripts read: every file under scripts/ but its notes and the guard's stand-ins. */
const SCRIPT = /^scripts\/(?!ssh-guard\/).*(?<!\.md)$/;

/** The scripts that run one of the programs themselves, and why each may. */
const NAMED: ReadonlyMap<string, string> = new Map([
	[
		"scripts/host-send-runtime.sh",
		"sends store paths to the lenders nix-offload's store files name",
	],
]);

/** One of the programs as a command's own word: after a line's start, a pipe, a list or a wrapper's words. */
const CALL =
	/(?:^|[;&|(]|\b(?:exec|timeout|command|env|nohup)\b[^\n#]*?\s)\s*(?:ssh|scp|sftp|rsync)\s+["'$\-\w]/;

/** How long a read of every script may take on a busy machine. */
const WALK = { timeout: 60_000 };

/** The lines of `text`, counted from 1, that run one of the programs: a comment's are passed by. */
function calls(text: string): number[] {
	return text
		.split("\n")
		.map((line, at) => ({ line: line.trimStart(), at: at + 1 }))
		.filter(({ line }) => !/^(?:#|\/\/|\*|\/\*)/.test(line))
		.filter(({ line }) => CALL.test(line))
		.map(({ at }) => at);
}

describe("the package's scripts that run ssh", () => {
	it("tell a call from a word about one", () => {
		// A matcher that finds nothing passes everything. This is the check
		// that it finds what it is meant to and lets the rest by.
		expect(
			calls('ssh "${words[@]}" "$@" || code=$?\n'),
			"a plain call is found",
		).toEqual([1]);
		expect(
			calls(
				'say "going"\n  timeout --foreground 30 ssh -- "$host" true\nexec scp a b\n',
			),
			"behind a wrapper's words too, on its line",
		).toEqual([2, 3]);
		expect(
			calls("list | rsync -a --files-from=- . skiff:there\n"),
			"and after a pipe",
		).toEqual([1]);
		expect(
			calls(
				"# ssh to the lender with its words\n * shown over its provider's ssh. Two\n// ssh -- host\n",
			),
			"a comment is no call",
		).toEqual([]);
		expect(
			calls(
				'say "the host $host isn\'t one ssh should be given"\nrest=${uri#ssh-ng://}\nkey=$(setting ssh-key "$settings")\n',
			),
			"nor is a word in a message, a store URI or a setting's name",
		).toEqual([]);
	});

	it("are the ones named, each still running it", WALK, () => {
		const running = packageFiles(ROOT)
			.filter((file) => SCRIPT.test(file))
			.filter(
				(file) => calls(readFileSync(join(ROOT, file), "utf8")).length > 0,
			)
			.sort();
		expect(
			running,
			"The package's scripts that run ssh, scp, sftp or rsync themselves are not the ones named. Name a new one in NAMED here and in docs/testing.md's part on the whole gate, with what it sends and to whom, or take its call out; take a name out of both where its script no longer runs one.",
		).toEqual([...NAMED.keys()].sort());
	});
});
