/**
 * A test run writes no record of a named home outside its own temp
 * folder: a run from a hypha's tree, cut under its repository in a
 * named home, wrote that it found no folder there into the machine's
 * own record, and no tree could be cut from that checkout after.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { thisMachine } from "../../../../lib/internal/machine/machine.ts";

/** The fence and its named homes as a new pi process loads them. */
async function anotherProcess() {
	vi.resetModules();
	const fence = await import("../../../../lib/internal/fence/fence.ts");
	const homes = await import(
		"../../../../lib/internal/fence/fence-repository-homes.ts"
	);
	return {
		guardsGitFolder: fence.guardsGitFolder,
		namedRepositoryHomes: homes.namedRepositoryHomes,
	};
}

/** Where pi records which folder each named home first was, under `home`. */
function records(home: string): string {
	return join(home, ".local", "state", "pi", "agentic-harness.pi", "fence");
}

/** Write the person's settings under `home`, naming `homes`. */
function naming(home: string, homes: unknown): void {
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
function repository(path: string): string {
	const git = join(path, ".git");
	for (const folder of ["objects", "refs", "hooks", "info"]) {
		mkdirSync(join(git, folder), { recursive: true });
	}
	writeFileSync(join(git, "HEAD"), "ref: refs/heads/main\n");
	writeFileSync(join(git, "config"), "[core]\n");
	return git;
}

describe.skipIf(process.platform !== "linux")(
	"a named home's record, read by a process the test runner started",
	() => {
		let root: string;
		let account: string;
		let runs: string;
		beforeEach(() => {
			root = realpathSync(mkdtempSync(join(tmpdir(), "named-homes-run-")));
			// A home folder beside the run's temp folder, as the account's
			// own lies outside it, and the run's temp folder named apart.
			account = join(root, "account");
			runs = join(root, "wharf");
			for (const folder of [account, runs, join(root, "temp")]) {
				mkdirSync(folder);
			}
			vi.stubEnv("TMPDIR", join(root, "temp"));
		});
		afterEach(() => {
			vi.unstubAllEnvs();
			vi.restoreAllMocks();
			rmSync(root, { recursive: true, force: true });
		});

		it("writes no record outside the run's temp folder, and says so", async () => {
			const said = vi.spyOn(process, "emitWarning").mockReturnValue();
			const git = repository(join(runs, "o", "r"));
			naming(account, [runs]);
			const { guardsGitFolder, namedRepositoryHomes } = await anotherProcess();

			expect(namedRepositoryHomes(account), "the home is kept").toEqual([runs]);
			expect(guardsGitFolder(git, account), "with no record, unguarded").toBe(
				false,
			);
			expect(existsSync(records(account)), "no record is written").toBe(false);
			const words = said.mock.calls.map(([warning]) => String(warning));
			expect(words, "said once").toHaveLength(1);
			expect(words[0], "the machine first").toMatch(
				new RegExp(`^On ${thisMachine()}, `),
			);
			expect(words[0], "the record it left alone").toContain(records(account));
			expect(words[0], "the run's temp folder").toContain(join(root, "temp"));
			expect(words[0], "a way to take").toContain(
				"Give the test a home folder in that temp folder",
			);
		});

		it("writes no doubt over a record outside the run's temp folder", async () => {
			const git = repository(join(runs, "o", "r"));
			naming(account, [runs]);
			// The record as a pi outside any test run wrote it.
			vi.stubEnv("VITEST", undefined);
			const pi = await anotherProcess();
			expect(pi.guardsGitFolder(git, account), "guarded as first read").toBe(
				true,
			);
			vi.stubEnv("VITEST", "true");
			vi.spyOn(process, "emitWarning").mockReturnValue();
			naming(account, []);
			const tested = await anotherProcess();
			expect(tested.namedRepositoryHomes(account), "unbound here").toEqual([]);
			naming(account, [runs]);

			vi.stubEnv("VITEST", undefined);
			const later = await anotherProcess();
			expect(
				later.guardsGitFolder(git, account),
				"guarded still for a pi outside the run",
			).toBe(true);
		});

		it("writes a record in the run's temp folder as any pi does", async () => {
			const home = join(root, "temp", "home");
			mkdirSync(home);
			const git = repository(join(runs, "o", "r"));
			naming(home, [runs]);
			const { guardsGitFolder } = await anotherProcess();

			expect(guardsGitFolder(git, home), "guarded as first read").toBe(true);
			expect(existsSync(records(home)), "its record is written").toBe(true);
		});
	},
);
