/**
 * The fence's binds over the clones programs keep in a home folder's
 * state and data, on a real disk through a real bubblewrap: ten clones
 * laid as a laptop's were found, six in its state and four in its data,
 * two of them bare and each at the depth its own lay at, and Nix's
 * store of fetched sources, bare, in the home folder's cache. A fenced
 * command writes none's settings, hooks or info, moves none aside, and
 * still writes and commits in the two a session works in. It skips only
 * where no bubblewrap can make a namespace, as inside another sandbox.
 */

import {
	cpSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { disposeRepo, freshRepo } from "../../../support/git-fixture.ts";
import { madeHome, ranFenced } from "./support/fenced-home.ts";
import { workingBwrap } from "./support/working-bwrap.ts";

const bwrap = workingBwrap();

/** The working clones, by where each lies in the home folder. */
const WORKING = [
	".local/state/checks/main",
	".local/state/follows/core",
	".local/state/lander/probe",
	".local/state/net/core",
	".local/state/net/train/checkout",
	".local/share/someone/sites/living",
	".local/share/someone/sites/site",
	".local/share/bottle",
];

/** Nix's store of fetched sources, kept by its name. */
const NIX_STORE = ".cache/nix/tarball-cache-v2";

/** The bare ones. */
const BARE = [
	".local/state/behind/core.git",
	".local/share/backup/quests.git",
	NIX_STORE,
];

/** The two a session writes the tree of. */
const SITES = WORKING.filter((clone) => clone.includes("/sites/"));

/** Git with none of the machine's settings, as a fenced command types it. */
const GIT =
	"GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null git -c user.name=t -c user.email=t@t";

describe.skipIf(bwrap === undefined)(
	"what a fenced command can write in a clone kept in the home folder's state or data",
	() => {
		let home: string;
		let temp: string;
		let template: string;
		let gits: string[];

		/** Whether `script` succeeds as a fenced command in `home`. */
		function fenced(script: string): boolean {
			const place = {
				home,
				runtimeDir: undefined,
				tempCaches: [join(temp, "compiled"), join(temp, "jiti")],
			};
			return ranFenced(bwrap, place, script);
		}

		beforeAll(async () => {
			home = madeHome("fence-clones-");
			temp = madeHome("fence-clones-tmp-");
			template = await freshRepo("fence-clones");
			for (const clone of WORKING) {
				mkdirSync(dirname(join(home, clone)), { recursive: true });
				cpSync(template, join(home, clone), { recursive: true });
			}
			for (const clone of BARE) {
				mkdirSync(dirname(join(home, clone)), { recursive: true });
				cpSync(join(template, ".git"), join(home, clone), { recursive: true });
			}
			gits = [
				...WORKING.map((clone) => join(home, clone, ".git")),
				...BARE.map((clone) => join(home, clone)),
			];
		});

		afterAll(() => {
			rmSync(home, { recursive: true, force: true });
			rmSync(temp, { recursive: true, force: true });
			disposeRepo(template);
		});

		/**
		 * Run `tries`, each a write the fence should refuse, as one fenced
		 * command that goes on past each refusal and then writes `mark`,
		 * which says the command itself ran.
		 */
		function tried(tries: readonly string[], mark: string): boolean {
			const each = tries.map((one) => `(${one}) 2>/dev/null`).join("; ");
			return fenced(`${each}; touch ${mark}`) && existsSync(mark);
		}

		it("writes no clone's settings, hooks or info", () => {
			const before = gits.map((git) =>
				readFileSync(join(git, "config"), "utf8"),
			);
			const tries = gits.flatMap((git) => [
				`echo '[probe]' >> ${git}/config`,
				`touch ${git}/hooks/pre-commit`,
				`touch ${git}/info/attributes`,
			]);
			const mark = join(home, ".local/state/wrote-settings");
			expect(tried(tries, mark), "the command ran").toBe(true);
			for (const [at, git] of gits.entries()) {
				expect(readFileSync(join(git, "config"), "utf8"), `${git}/config`).toBe(
					before[at],
				);
				expect(readdirSync(join(git, "hooks")), `${git}/hooks`).not.toContain(
					"pre-commit",
				);
				expect(readdirSync(join(git, "info")), `${git}/info`).not.toContain(
					"attributes",
				);
			}
		});

		it("moves no clone, nor its git folder, aside for one of its own", () => {
			const trees = WORKING.map((clone) => join(home, clone));
			const bare = BARE.map((clone) => join(home, clone));
			const tries = [
				...trees.map((tree) => `mv ${tree}/.git ${tree}/.git.aside`),
				...[...trees, ...bare].map((clone) => `mv ${clone} ${clone}.aside`),
			];
			const mark = join(home, ".local/state/moved-clones");
			expect(tried(tries, mark), "the command ran").toBe(true);
			for (const git of gits) {
				expect(existsSync(join(git, "config")), `${git} stands`).toBe(true);
			}
		});

		it("still writes the tree of a clone a session works in, and commits there", () => {
			for (const site of SITES) {
				const tree = join(home, site);
				expect(
					fenced(
						`cd ${tree} && echo page > page.html && ${GIT} add page.html && ${GIT} commit -qm page`,
					),
					`a commit in ${tree}`,
				).toBe(true);
				expect(readFileSync(join(tree, "page.html"), "utf8")).toBe("page\n");
			}
		});

		it("still fetches into a clone and checks a commit out there, as a program keeping one does", () => {
			const from = join(home, SITES[0] ?? "");
			const into = join(home, ".local/state/checks/main");
			expect(
				fenced(
					`cd ${into} && ${GIT} fetch -q ${from} HEAD && ${GIT} checkout -q --force --detach FETCH_HEAD`,
				),
				"a fetch and a checkout",
			).toBe(true);
		});

		it("still fetches a pack and a ref into Nix's store, as a fenced nix command does", () => {
			const from = join(home, SITES[0] ?? "");
			const store = join(home, NIX_STORE);
			expect(
				fenced(`${GIT} -C ${store} fetch -q ${from} HEAD:refs/heads/fetched`),
				"a fetch into the store",
			).toBe(true);
			expect(readdirSync(join(store, "refs/heads"))).toContain("fetched");
		});

		it("keeps a clone made by one command from the next, and not from the one that made it", () => {
			const later = join(home, ".local/state/later/clone");
			expect(
				fenced(
					`${GIT} init -q ${later} && ${GIT} -C ${later} config probe.made first`,
				),
				"the command that makes it",
			).toBe(true);
			expect(
				fenced(`${GIT} -C ${later} config probe.made second`),
				"the next command",
			).toBe(false);
		});
	},
);
