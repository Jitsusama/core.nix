/**
 * A hidden name below a scratch's top as a carry packs it
 * (lib/internal/carry/scratch-packed.ts) and as the machine it lands
 * on lays it (lib/internal/carry/scratch-laid.ts): a copy of a source
 * tree holds a `.gitignore`, and a tree is not whole without it, so
 * it goes as any other name does, last, where the machine it goes to
 * lays it. What is right in the scratch, what git reads as its own
 * folder and what is named for a sign-in stay as they did.
 *
 * On 16 December a move between two cloud machines left seven of a
 * scratch's eighteen entries behind, each counted as needed, and all
 * seven were hidden names: one folder right in the scratch, and six
 * `.gitignore` and `.gitattributes` files in plain copies of trees.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { layScratch } from "../../../../lib/internal/carry/scratch-laid.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import {
	laysFor,
	packedWhole,
} from "../../../../lib/internal/carry/scratch-parts-packed.ts";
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

interface Bounds {
	readonly archiveBytes: number;
	readonly fileBytes: number;
	readonly entries: number;
}

const WIDE: Bounds = { archiveBytes: 1 << 20, fileBytes: 1 << 16, entries: 64 };

/** Packs for a machine that lays hidden names, unless `lays` says not. */
const packed = (
	at: Places & { readonly apart?: string },
	lays = true,
	bounds?: Bounds,
) =>
	packScratch({
		...at,
		name: NAME,
		taken: [],
		...(lays ? { hiddenGoes: true } : {}),
		...(bounds ? { bounds } : {}),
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

	it("is written after all else, the paths a list keeps too", async () => {
		const at = places();
		wrote(at.scratch, "KEEP", "target/release/app\n");
		wrote(at.scratch, "lab/.config/nextest.toml", "retries = 2\n");
		wrote(at.scratch, "lab/.gitignore", "out/\n");
		wrote(at.scratch, "lab/notes.md", "read\n");
		wrote(at.scratch, "target/release/app", "the binary\n");
		wrote(at.scratch, "zeta.md", "named after them\n");

		expect(await packed(at)).toMatchObject({ files: 6, stayedNeeded: 0 });
		expect(pathsIn(at)).toEqual([
			"KEEP",
			"lab",
			"lab/notes.md",
			"zeta.md",
			"target/release/app",
			"lab/.config",
			"lab/.config/nextest.toml",
			"lab/.gitignore",
		]);
	});

	it("takes no entry a name that is not hidden needs, and stays itself where it has no room", async () => {
		const at = places();
		wrote(at.scratch, "lab/.venv/bin/python", "a link's copy\n");
		wrote(at.scratch, "lab/.venv/pyvenv.cfg", "home = /usr\n");
		wrote(at.scratch, "lab/.gitignore", ".venv/\n");
		wrote(at.scratch, "lab/notes.md", "read\n");
		wrote(at.scratch, "zeta.md", "named after it\n");

		expect(await packed(at, true, { ...WIDE, entries: 5 })).toMatchObject({
			files: 3,
			stayed: [
				{ path: "lab/.venv/", why: "past 5 entries in all", needed: true },
			],
			stayedNeeded: 1,
		});
		expect(pathsIn(at)).toEqual([
			"lab",
			"lab/notes.md",
			"zeta.md",
			"lab/.gitignore",
		]);
	});

	it("is the first to stay where the archive's bytes are passed, the largest first", async () => {
		const at = places();
		// The largest file of all is no hidden name's, and goes.
		wrote(at.scratch, "notes.md", "n".repeat(3000));
		wrote(at.scratch, "lab/.cache/big", "b".repeat(2000));
		wrote(at.scratch, "lab/.cache/small", "s".repeat(100));

		expect(
			await packed(at, true, { ...WIDE, archiveBytes: 7000 }),
		).toMatchObject({
			files: 2,
			stayed: [
				{ path: "lab/.cache/big", why: "past 7000 bytes in all", needed: true },
			],
			stayedNeeded: 1,
		});
		expect(pathsIn(at)).toEqual([
			"lab",
			"notes.md",
			"lab/.cache",
			"lab/.cache/small",
		]);
	});

	it("goes in parts with the rest, last, on a carry that may pack them", async () => {
		const at = places();
		wrote(at.scratch, "lab/.gitignore", "out/\n");
		wrote(at.scratch, "lab/a.bin", "a".repeat(3000));
		wrote(at.scratch, "zeta.md", "named after it\n");
		const lays = `{"takes":1,"scratchParts":true,"scratchPartsAwaited":true,"scratchHidden":true}`;

		const went = await packedWhole(
			{
				scratch: at.scratch,
				session: { id: "hidden-goer" },
				...laysFor({ to: "tern", bulk: true, takes: lays }, "skiff"),
			},
			at.into,
			[[], []],
			{
				one: { archiveBytes: 4096, fileBytes: 2048, entries: 64 },
				part: { bytes: 1 << 20, entries: 16 },
				disk: async () => ({ used: 1_000_000, free: 99_000_000 }),
			},
		);

		expect(went?.said).toMatchObject({ files: 3, stayed: [] });
		const part = join(at.scratch, "bulk", "skiff", "hidden-goer.scratch.1.tar");
		expect(pathsHeldIn(part)).toEqual([
			"lab",
			"lab/a.bin",
			"zeta.md",
			"lab/.gitignore",
		]);
	});

	it("stays for a carry whose landing lays parts and says no word of hidden names", () => {
		const older = `{"takes":1,"scratchParts":true,"scratchPartsAwaited":true}`;

		expect(laysFor({ to: "tern", bulk: true, takes: older }, "skiff")).toEqual({
			parts: "skiff",
		});
		expect(laysFor({ to: "tern" }, "skiff")).toEqual({});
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

/** What a landing lays of an archive holding `first`, then `file`. */
const laidAfter = (first: string, file: string) => {
	const there = places("there");
	const archive = archiveOf(join(there.into, NAME), [
		{ path: first, holds: "a tree's own\n" },
		{ path: file, holds: "what signs in\n" },
	]);
	return layScratch({ archive, scratch: there.scratch, now: NOW });
};

/** A laying that took the first file and refused the sign-in after it. */
const SIGN_IN_REFUSED = {
	laid: false,
	files: 1,
	stayed: [{ why: expect.stringMatching(/named for a secret/) }],
};

describe("a hidden name that stays wherever it lies", () => {
	it.each([
		["lab/.env", "lab/.env"],
		["lab/.env.local", "lab/.env.local"],
		["lab/.env-staging", "lab/.env-staging"],
		["lab/.ENV.production", "lab/.ENV.production"],
		["lab/.envrc", "lab/.envrc"],
		["lab/.netrc", "lab/.netrc"],
		["lab/.npmrc", "lab/.npmrc"],
		["lab/.yarnrc.yml", "lab/.yarnrc.yml"],
		["lab/.pypirc", "lab/.pypirc"],
		["lab/.git-credentials", "lab/.git-credentials"],
		["lab/.pgpass", "lab/.pgpass"],
		["lab/.dockercfg", "lab/.dockercfg"],
		["lab/.sentryclirc", "lab/.sentryclirc"],
		["lab/.databrickscfg", "lab/.databrickscfg"],
		["lab/rclone/rclone.conf", "lab/rclone/rclone.conf"],
		["lab/agent/auth.json", "lab/agent/auth.json"],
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
			expect(laidAfter("first.md", file)).toMatchObject(SIGN_IN_REFUSED);
		},
	);

	it.each([
		["lab/home/.config/gh/hosts.yml"],
		["lab/home/.config/gh/config.yml"],
		["lab/home/.config/GH/Hosts.yml"],
		["lab/home/.config/hub/config.yml"],
		["lab/home/.config/glab-cli/config.yml"],
		["lab/home/.m2/settings.xml"],
	])(
		"%s, a sign-in by the folder it lies in, is not packed and not laid",
		async (file) => {
			const at = places();
			const plain = `lab/${file.split("/").at(-1)}`;
			wrote(at.scratch, file, "what signs in\n");
			wrote(at.scratch, plain, "a tree's own\n");

			expect(await packed(at)).toMatchObject({
				files: 1,
				stayed: [{ path: file, ...SECRET }],
				stayedNeeded: 1,
			});
			expect(pathsIn(at).filter((path) => !path.includes("home"))).toEqual([
				"lab",
				plain,
			]);
			expect(pathsIn(at)).not.toContain(file);
			expect(laidAfter(plain, file)).toMatchObject(SIGN_IN_REFUSED);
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

	it.each([
		"lab/.env.example",
		"lab/.env.sample",
		"lab/.ENV.Template",
		"lab/.environment",
	])("%s, which a tree holds to show an environment's shape, goes and is laid", async (file) => {
		const at = places();
		wrote(at.scratch, file, "NAME=\n");

		expect(await packed(at)).toMatchObject({ files: 1, stayed: [] });
		const { laid } = laidElsewhere(at);
		expect(laid).toMatchObject({ laid: true, files: 1, stayed: [] });
	});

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
