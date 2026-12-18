/**
 * What the tests of the fence's named repository homes lay on a disk
 * of their own: the person's settings naming homes under a home folder,
 * where pi keeps its records of them there, and a repository's git
 * folder as a clone leaves one.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** Where pi records which folder each named home first was, under `home`. */
export function records(home: string): string {
	return join(home, ".local", "state", "pi", "agentic-harness.pi", "fence");
}

/** Write the person's settings under `home`, naming `homes`. */
export function naming(home: string, homes: unknown): void {
	const folder = join(home, ".config", "pi", "agentic-harness.pi");
	mkdirSync(folder, { recursive: true });
	writeFileSync(
		join(folder, "config.json"),
		JSON.stringify({
			version: 1,
			sections: { fence: { repositoryHomes: homes } },
		}),
	);
}

/** A plain repository's git folder at `path`, as a clone leaves one. */
export function repository(path: string): string {
	const git = join(path, ".git");
	for (const folder of ["objects", "refs", "hooks", "info"]) {
		mkdirSync(join(git, folder), { recursive: true });
	}
	writeFileSync(join(git, "HEAD"), "ref: refs/heads/main\n");
	writeFileSync(join(git, "config"), "[core]\n");
	return git;
}
