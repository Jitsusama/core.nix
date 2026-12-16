/**
 * A hidden name below a scratch's top as a carry packs it
 * (lib/internal/carry/scratch-packed.ts) and as the machine it lands
 * on lays it (lib/internal/carry/scratch-laid.ts): a copy of a source
 * tree holds a `.gitignore`, and a tree is not whole without it, so
 * it goes as any other name does, last, where the machine it goes to
 * lays it. What is right in the scratch, what git reads as its own
 * folder and what is named for a sign-in stay as they did.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { layScratch } from "../../../../lib/internal/carry/scratch-laid.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	archiveOf,
	type Places,
	pathsHeldIn,
	placesIn,
	wrote,
} from "./support/scratch-archive.ts";

const NAME = "hidden-goer.scratch.tar";

const HIDDEN = { why: "a hidden name", needed: true };
const SECRET = { why: "named for a secret", needed: true };

/** The landing machine's clock, in milliseconds. */
const NOW = 1_797_450_000_000;

const made: string[] = [];
afterEach(() => removeAll(made));

const places = (name = "goes"): Places =>
	placesIn(folder(made, name), "QEST-20261216-HIDDEN");

/** Packs for a machine that lays hidden names, unless `lays` says not. */
const packed = (at: Places & { readonly apart?: string }, lays = true) =>
	packScratch({
		...at,
		name: NAME,
		taken: [],
		...(lays ? { hiddenGoes: true, tmpGoes: true } : {}),
	});

const pathsIn = (at: Places) => pathsHeldIn(join(at.into, NAME));

/** The archive at `at` laid into a scratch of another machine's. */
function laidElsewhere(at: Places) {
	const there = places("there");
	const archive = join(at.into, NAME);
	const laid = layScratch({ archive, scratch: there.scratch, now: NOW });
	return { laid, there };
}

/** The seven hidden names one real move left behind, as it held them. */
const TERRAFORM = ["main-empty", "main", "mut/a", "mut/b"].map(
	(flow) => `flows/${flow}/deploy/loadtest/terraform/.gitignore`,
);
const FIXTURES = ["mut/a", "mut/b"].map(
	(flow) => `flows/${flow}/tests/fixtures/deploy-output/.gitattributes`,
);

function copiesOfATree(scratch: string): void {
	wrote(scratch, ".stays/note.md", "kept here\n");
	for (const path of TERRAFORM) wrote(scratch, path, ".terraform/\n");
	for (const path of FIXTURES) wrote(scratch, path, "*.json -diff\n");
	wrote(scratch, "flows/main/README.md", "read\n");
}

describe("a hidden name below a scratch's top, for a machine that lays it", () => {
	it("goes with the tree it lies in, and only the one right in the scratch stays", async () => {
		const at = places();
		copiesOfATree(at.scratch);

		expect(await packed(at)).toMatchObject({
			files: 7,
			stayed: [{ path: ".stays/", ...HIDDEN }],
			stayedNeeded: 1,
		});
		const { laid, there } = laidElsewhere(at);
		expect(laid).toMatchObject({ laid: true, files: 7, stayed: [] });
		for (const path of [...TERRAFORM, ...FIXTURES]) {
			expect(readFileSync(join(there.scratch, path), "utf8"), path).toBe(
				path.endsWith(".gitignore") ? ".terraform/\n" : "*.json -diff\n",
			);
		}
	});

	it("stays, each named and needed, for a machine that says no such word", async () => {
		const at = places();
		copiesOfATree(at.scratch);

		const said = await packed(at, false);

		expect(said).toMatchObject({ files: 1, stayedNeeded: 7 });
		expect(said?.stayed.map((one) => one.path).sort()).toEqual(
			[".stays/", ...TERRAFORM, ...FIXTURES].sort(),
		);
		expect(pathsIn(at).filter((path) => /(^|\/)\./.test(path))).toEqual([]);
	});

	it("is written after all else, a list's paths and the temporary folder too", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "target/release/app\n");
		wrote(at.scratch, "lab/.config/nextest.toml", "retries = 2\n");
		wrote(at.scratch, "lab/.gitignore", "out/\n");
		wrote(at.scratch, "lab/notes.md", "read\n");
		wrote(at.scratch, "target/release/app", "the binary\n");
		wrote(at.scratch, "tmp/.cache/seen", "once\n");
		wrote(at.scratch, "tmp/run.log", "measured\n");
		wrote(at.scratch, "zeta.md", "named after them\n");

		expect(await packed(at)).toMatchObject({ files: 8, stayedNeeded: 0 });
		expect(pathsIn(at)).toEqual([
			"KEEP",
			"lab",
			"lab/notes.md",
			"zeta.md",
			"target/release/app",
			"tmp",
			"tmp/run.log",
			"lab/.config",
			"lab/.config/nextest.toml",
			"lab/.gitignore",
			"tmp/.cache",
			"tmp/.cache/seen",
		]);
	});

	it("is taken out of a folder left by a list that names it, and laid where it lands", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "target/.cargo/config.toml\n.hidden\n");
		wrote(at.scratch, "target/.cargo/config.toml", "[build]\n");
		wrote(at.scratch, "target/debug/app", "the binary\n");
		wrote(at.scratch, ".hidden", "unseen\n");

		expect(await packed(at)).toMatchObject({
			files: 2,
			stayed: [
				{ path: ".hidden", ...HIDDEN },
				{ path: "target/", why: "build output", needed: false },
			],
			stayedNeeded: 1,
		});
		expect(pathsIn(at)).toEqual(["KEEP", "target/.cargo/config.toml"]);
		const { laid, there } = laidElsewhere(at);
		expect(laid).toMatchObject({ laid: true, files: 2, stayed: [] });
		expect(
			readFileSync(join(there.scratch, "target/.cargo/config.toml"), "utf8"),
		).toBe("[build]\n");
	});

	it("stays right in the quest's folder apart, and goes below it", async () => {
		const at = places();
		const apart = join(at.into, "cache", "QEST-20261216-HIDDEN");
		wrote(at.scratch, "notes.md", "read\n");
		wrote(apart, ".direnv/flake", "a link's leaving\n");
		wrote(apart, "runs/.gitkeep", "");

		expect(await packed({ ...at, apart })).toMatchObject({
			files: 2,
			stayed: [{ path: `${apart}/.direnv/`, ...HIDDEN }],
			stayedNeeded: 1,
		});
		expect(pathsIn(at)).toEqual(["notes.md", "runs", "runs/.gitkeep"]);
	});
});

describe("a hidden name that stays wherever it lies", () => {
	it.each([
		["lab/.env", "lab/.env"],
		["lab/.env.local", "lab/.env.local"],
		["lab/.ENV.production", "lab/.ENV.production"],
		["lab/.envrc", "lab/.envrc"],
		["lab/.netrc", "lab/.netrc"],
		["lab/.npmrc", "lab/.npmrc"],
		["lab/.yarnrc.yml", "lab/.yarnrc.yml"],
		["lab/.pypirc", "lab/.pypirc"],
		["lab/.git-credentials", "lab/.git-credentials"],
		["lab/.pgpass", "lab/.pgpass"],
		["lab/.dockercfg", "lab/.dockercfg"],
		["lab/home/.aws/config", "lab/home/.aws/"],
		["lab/home/.ssh/known_hosts", "lab/home/.ssh/"],
		["lab/home/.docker/config.json", "lab/home/.docker/"],
		["lab/home/.kube/config", "lab/home/.kube/"],
		["lab/home/.gnupg/pubring.kbx", "lab/home/.gnupg/"],
		["lab/home/.azure/accessTokens.json", "lab/home/.azure/"],
	])(
		"%s, named for a sign-in, is not packed and not laid",
		async (file, named) => {
			const at = places();
			wrote(at.scratch, file, "what signs in\n");
			wrote(at.scratch, "lab/.gitignore", "out/\n");

			expect(await packed(at)).toMatchObject({
				files: 1,
				stayed: [{ path: named, ...SECRET }],
				stayedNeeded: 1,
			});
			expect(pathsIn(at).filter((path) => /(^|\/)\./.test(path))).toEqual([
				"lab/.gitignore",
			]);

			const there = places("there");
			const archive = archiveOf(join(there.into, NAME), [
				{ path: "first.md", holds: "1\n" },
				{ path: file, holds: "what signs in\n" },
			]);
			expect(
				layScratch({ archive, scratch: there.scratch, now: NOW }),
			).toMatchObject({
				laid: false,
				files: 1,
				stayed: [{ why: expect.stringMatching(/named for a secret/) }],
			});
		},
	);

	it.each([
		["git's own folder", "lab/.git/hooks/post-merge"],
		["git's own file", "lab/.git"],
		["git's folder as a disk that folds case reads it", "lab/.GIT/config"],
		["git's folder as a Mac's disk reads it", "lab/.g\u200cit/config"],
		["git's folder as a disk that drops a last dot reads it", "lab/.git./x"],
		["right in the scratch", ".gitignore"],
	])(
		"an archive's path under %s is not laid, nor anything after it",
		(_, path) => {
			const there = places("there");
			const archive = archiveOf(join(there.into, NAME), [
				{ path: "first.md", holds: "1\n" },
				{ path, holds: "run me\n" },
				{ path: "after.md", holds: "2\n" },
			]);

			expect(
				layScratch({ archive, scratch: there.scratch, now: NOW }),
			).toMatchObject({
				laid: false,
				files: 1,
				stayed: [{ why: expect.stringMatching(/a hidden name/) }],
			});
		},
	);

	it("stays as git's own where a walk meets it spelled another way, with all it holds", async () => {
		const at = places();
		wrote(at.scratch, "lab/.GIT/config", "[core]\n");
		wrote(at.scratch, "lab/.github/workflows/ci.yml", "on: push\n");

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [{ path: "lab/.GIT/", ...HIDDEN }],
			stayedNeeded: 1,
		});
		expect(pathsIn(at)).toEqual([
			"lab",
			"lab/.github",
			"lab/.github/workflows",
			"lab/.github/workflows/ci.yml",
		]);
	});

	it("stays with the checkout it lies in, which is named once", async () => {
		const at = places();
		wrote(at.scratch, "clone/.git/HEAD", "ref: refs/heads/main\n");
		wrote(at.scratch, "clone/.gitignore", "out/\n");

		expect(await packed(at)).toMatchObject({
			files: 0,
			stayed: [{ path: "clone/", why: "a git checkout", needed: true }],
		});
	});
});
