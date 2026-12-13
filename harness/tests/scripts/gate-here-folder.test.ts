/**
 * The merge gates where the package is a folder of origin's repository
 * rather than its top, which their word for the folder (GATE_FOLDER in
 * gate-objects.sh) says. A gate then makes commits of its own that hold
 * the folder as a repository's top, for main, for the commit asked and
 * for where it was cut, and judges those, so every step after reads
 * what it read before. The word is the scripts' own, so each case runs
 * a copy of them with the word written in, or the scripts themselves
 * once they name a folder, on a cloud room, where a gate runs its check
 * itself. Each runs twice: with the folder the scripts name, and with
 * that folder one folder down, since the word may name a path.
 * merge-gate.sh whole, with its real tools, is
 * merge-gate-folder.test.ts's.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { git } from "../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs this file when a script
// it runs changes alone; it runs copies of them, made below.
import "../../scripts/gate-objects.sh";
import "../../scripts/host-gate.sh";
import "../../scripts/lent-check-gate.sh";
// The check a gate runs on a room is the commit's own, which each case
// commits a stand-in for.
import "../../scripts/lent-check-run.sh";
import "../../scripts/merge-gate.sh";
import { folderPackage } from "./support/folder-package.ts";
import { folderRead } from "./support/gate-folder.ts";
import {
	answer,
	change,
	gateHome,
	kept,
	type Machine,
	program,
	machine as room,
	runs,
} from "./support/room-gates.ts";

const made: string[] = [];
afterEach(() => {
	removeAll(made);
});

/** A cloud room for one case, which goes when the case ends. */
const machine = (): Promise<Machine> => room(made);

/** The gates' cases, with the package kept in the folder `PKG`. */
function folderGates(PKG: string): void {
	/** A name beside the folder that differs from its own only by case. */
	const TWIN = join(dirname(PKG), basename(PKG).toUpperCase());
	/** A machine a person works at, which is no cloud room. */
	const KESTREL = "kestrel";
	/** What a refusal tells a branch behind main's package to do. */
	const REBASE =
		"Rebase the branch on origin/main, push, and merge the new head.";
	/** A file long enough that git follows it where it moves. */
	const FOLLOWED = Array.from(
		{ length: 12 },
		(_, n) => `export const line${n} = ${n};\n`,
	).join("");
	const {
		store,
		gatesReading,
		committed,
		packaged,
		landed,
		moved,
		judgedAs,
		madeByAGate,
	} = folderPackage(made, PKG);

	it("judge the folder as a repository's top, at a commit of their own making, and say both", async () => {
		const on = await machine();
		await packaged(on);
		const sha = await moved(on, `${PKG}/lib/tidy.ts`, "elsewhere/tidy.ts");

		const answered = await answer(on, gatesReading(PKG).lent, sha);

		expect(answered.code, answered.said).toBe(0);
		const { head, base } = judgedAs(answered.said, sha);
		expect(answered.said).toContain(
			`the check passed here at ${sha} (the folder ${PKG} as ${head}) against ${base}`,
		);
		expect(answered.said, "host-gate makes the very same commit").toContain(
			`host-gate: ${sha} (the folder ${PKG} as ${head}) touches nothing`,
		);
		expect(
			kept(on, sha, "lent-check"),
			"the run is kept by the commit asked",
		).toContain(`checked ${head} against ${base} in ${gateHome(on)}/tree.`);
		expect(
			(await git(store(on), "ls-tree", "-r", "--name-only", head)).split("\n"),
			"the package's files, as the top, and nothing from beside it",
		).toEqual([
			"lib/apart.ts",
			"lib/loaded.ts",
			"lib/tidy.ts",
			"scripts/lent-check-run.sh",
			"scripts/pi-host.ts",
		]);
	});

	it("leave the commits they make in the store: named by no ref, made by the gate's own name at a fixed time, sent nowhere", async () => {
		const on = await machine();
		const main = await packaged(on);
		const sha = await moved(on, `${PKG}/lib/tidy.ts`);

		const answered = await answer(on, gatesReading(PKG).lent, sha);

		const { head } = judgedAs(answered.said, sha);
		expect(
			(await git(store(on), "for-each-ref", "--format=%(refname)")).split("\n"),
		).toEqual([main, sha].sort().map((id) => `refs/gate/commits/${id}`));
		expect(await madeByAGate(on), "the cut, main and the head").toHaveLength(3);
		const commit = await git(store(on), "cat-file", "-p", head);
		expect(commit).toContain(
			"author merge-gate <merge-gate@localhost> 0 +0000",
		);
		expect(commit, "or another gate would make another commit").toContain(
			"committer merge-gate <merge-gate@localhost> 0 +0000",
		);
		expect(commit).not.toContain("gpgsig");
		for (const elsewhere of [on.origin, on.checkout]) {
			await expect(
				git(elsewhere, "cat-file", "-e", head),
				elsewhere,
			).rejects.toThrow();
		}
	});

	it("make no commit, and say none, where the package is the repository's top", async () => {
		const on = await machine();
		const sha = await change(on, "lib/tidy.ts");

		const answered = await answer(on, gatesReading("").lent, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(`the check passed here at ${sha} against `);
		expect(answered.said).not.toContain("the folder");
		expect(await madeByAGate(on)).toEqual([]);
	});

	it("find nothing changed in a head that moves nothing under the folder, and run nothing", async () => {
		const on = await machine();
		await packaged(on);
		const sha = await moved(on, "elsewhere/host/engine/engine.ts");

		const answered = await answer(on, gatesReading(PKG).lent, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain("changes nothing beside");
		expect(answered.said).toContain("touches nothing pi hosts run");
		expect(runs(on)).toBe(0);
	});

	it("run test:host at the folder's commit for a change under its host folder", async () => {
		const on = await machine();
		await packaged(on);
		const sha = await moved(on, `${PKG}/host/engine/engine.ts`);

		const answered = await answer(on, gatesReading(PKG).host, sha);

		expect(answered.code, answered.said).toBe(0);
		const head = new RegExp(`the folder ${PKG} as ([0-9a-f]{40})`).exec(
			answered.said,
		)?.[1];
		expect(answered.said).toContain(
			`test:host passed here at ${sha} (the folder ${PKG} as ${head}) on ${on.runtime}`,
		);
		expect(kept(on, sha, "test-host")).toContain(
			`test:host at ${head} on ${on.runtime}`,
		);
	});

	describe("host-gate.sh, handed a folder for the pass and what the whole gate began at", () => {
		/**
		 * Main's package as the gate before this one made it, to judge
		 * `sha` beside: the commit of a gate's making that is neither the
		 * head's nor the one the two were cut from.
		 */
		async function began(
			on: Machine,
			lent: string,
			sha: string,
		): Promise<string> {
			const answered = await answer(on, lent, sha);
			expect(answered.code, answered.said).toBe(0);
			const { head, base } = judgedAs(answered.said, sha);
			const mains = (await madeByAGate(on)).filter(
				(commit) => commit !== head && commit !== base,
			);
			expect(mains, "main's package, as a gate made it").toHaveLength(1);
			return mains[0] ?? "";
		}

		/** Lands `file` on origin's main, leaving the branch `work` as it was. */
		async function mainMoves(on: Machine, file: string): Promise<string> {
			await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
			writeFileSync(join(on.checkout, file), "main's, since\n");
			await git(on.checkout, "add", file);
			await landed(on, "main moves");
			return git(on.checkout, "rev-parse", "origin/main");
		}

		it("writes the pass once test:host has passed here", async () => {
			const on = await machine();
			const main = await packaged(on);
			const sha = await moved(on, `${PKG}/host/engine/engine.ts`);
			const out = join(folder(made, "out"), "pass");
			const gates = gatesReading(PKG);

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${await began(on, gates.lent, sha)}`,
			});

			expect(answered.code, answered.said).toBe(0);
			expect(answered.said).toContain("test:host passed here at");
			expect(readFileSync(join(out, "rc.txt"), "utf8")).toBe("rc=0\n");
			expect(
				readFileSync(join(out, `gate-${sha.slice(0, 8)}.log`), "utf8").split(
					"\n",
				)[0],
			).toBe(`head ${sha} base ${main} tip none`);
		});

		it("writes the pass against origin's newest main, where main moved only beside the folder after the whole gate began", async () => {
			const on = await machine();
			await packaged(on);
			const sha = await moved(on, `${PKG}/lib/apart.ts`);
			const out = join(folder(made, "out"), "pass");
			const gates = gatesReading(PKG);
			const before = await began(on, gates.lent, sha);
			const main = await mainMoves(on, "README.md");

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${before}`,
			});

			expect(answered.code, answered.said).toBe(0);
			expect(
				readFileSync(join(out, `gate-${sha.slice(0, 8)}.log`), "utf8").split(
					"\n",
				)[0],
			).toBe(`head ${sha} base ${main} tip none`);
			expect(readFileSync(join(out, "rc.txt"), "utf8")).toBe("rc=0\n");
		});

		it("ends 1, writing none, where origin's main moved the package after the whole gate began", async () => {
			const on = await machine();
			await packaged(on);
			const sha = await moved(on, `${PKG}/lib/apart.ts`);
			const out = join(folder(made, "out"), "pass");
			const gates = gatesReading(PKG);
			const before = await began(on, gates.lent, sha);
			const main = await mainMoves(on, `${PKG}/lib/loaded.ts`);

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${before}`,
			});

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(
				`host-gate: ${sha} passed, but origin's main moved under ${PKG} while the gates ran (the folder as ${before} when the whole gate began, and as `,
			);
			expect(answered.said).toContain(` at ${main} now), so no one main`);
			expect(answered.said).toContain(
				`Ask again: HARNESS_GATE_OUT=FOLDER bash ${gates.whole} ${sha}`,
			);
			expect(existsSync(out), "a folder made for the pass").toBe(false);
		});

		it("ends 1 for a pass it can't write once the gates have run, naming the folder and the call that asks again", async () => {
			const on = await machine();
			await packaged(on);
			const sha = await moved(on, `${PKG}/lib/apart.ts`);
			const file = join(folder(made, "out"), "file");
			writeFileSync(file, "");
			const out = join(file, "pass");
			const gates = gatesReading(PKG);

			const answered = await answer(on, gates.host, sha, undefined, {
				HARNESS_GATE_OUT: out,
				HARNESS_GATE_WHOLE: `${sha} ${await began(on, gates.lent, sha)}`,
			});

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(
				`host-gate: ${sha} passed, but its pass couldn't be written in ${out}, the folder HARNESS_GATE_OUT names`,
			);
			expect(answered.said).toContain(
				`ask again: HARNESS_GATE_OUT=FOLDER bash ${gates.whole} ${sha}`,
			);
		});
	});

	it("walk what main's host reaches from the folder, where no pattern names the change", async () => {
		const on = await machine();
		await packaged(on);
		const gates = gatesReading(PKG);
		const loaded = await moved(on, `${PKG}/lib/loaded.ts`);
		const reached = await answer(on, gates.host, loaded);
		const apart = await moved(on, `${PKG}/lib/apart.ts`);
		const unreached = await answer(on, gates.host, apart);

		expect(reached.code, reached.said).toBe(0);
		expect(reached.said).toContain("test:host passed here at");
		expect(unreached.code, unreached.said).toBe(0);
		expect(unreached.said).toContain("touches nothing pi hosts run");
		expect(unreached.said).not.toContain("couldn't be walked");
		expect(runs(on), "only the module the host loads asked a run").toBe(1);
	});

	it("refuse every head where the word names no folder on main, as the gate's to mend", async () => {
		const on = await machine();
		const main = await packaged(on);
		const sha = await moved(on, `${PKG}/lib/tidy.ts`);

		const answered = await answer(on, gatesReading("absent").lent, sha);

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(
			`main's ${main} holds no folder absent, which the gate reads the package from`,
		);
		expect(answered.said).toContain(
			"That is the gate's to mend, not the branch's",
		);
		expect(runs(on)).toBe(0);
	});

	it.each([
		[
			"holds no such folder",
			["lib/tidy.ts"],
			(sha: string) =>
				`${sha} holds no folder ${PKG}, where the package is on main`,
		],
		[
			"brings the folder itself",
			[`${PKG}/lib/tidy.ts`],
			(sha: string, cut: string) =>
				`${sha} was cut from main at ${cut}, which holds no folder ${PKG}`,
		],
	])(
		"refuse a head cut before the package came that %s, saying to rebase",
		async (_, files, refusal) => {
			const on = await machine();
			const cut = await git(on.checkout, "rev-parse", "origin/main");
			const sha = await moved(on, ...files);
			await packaged(on);

			const answered = await answer(on, gatesReading(PKG).lent, sha);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(refusal(sha, cut));
			expect(answered.said).toContain(REBASE);
			expect(runs(on)).toBe(0);
		},
	);

	it.each([
		[
			"a submodule, at main's own tree of the folder",
			async (on: Machine) => {
				const tree = await git(on.checkout, "rev-parse", `origin/main:${PKG}`);
				await git(on.checkout, "rm", "-r", "-q", "--cached", PKG);
				await git(
					on.checkout,
					"update-index",
					"--add",
					"--cacheinfo",
					`160000,${tree},${PKG}`,
				);
			},
		],
		[
			"a link to a folder beside it",
			async (on: Machine) => {
				await git(on.checkout, "rm", "-r", "-q", PKG);
				mkdirSync(dirname(join(on.checkout, PKG)), { recursive: true });
				symlinkSync(".", join(on.checkout, PKG));
				await git(on.checkout, "add", PKG);
			},
		],
		[
			"a file",
			async (on: Machine) => {
				await git(on.checkout, "rm", "-r", "-q", PKG);
				mkdirSync(dirname(join(on.checkout, PKG)), { recursive: true });
				writeFileSync(join(on.checkout, PKG), "no folder\n");
				await git(on.checkout, "add", PKG);
			},
		],
		[
			"a path through a link, at its first name",
			async (on: Machine) => {
				const first = PKG.split("/")[0] ?? PKG;
				await git(on.checkout, "rm", "-r", "-q", PKG);
				if (!existsSync(join(on.checkout, first)))
					symlinkSync(".", join(on.checkout, first));
				await git(on.checkout, "add", "-A");
			},
		],
	])(
		"refuse a head that holds the folder as %s, which is no folder",
		async (_, held) => {
			const on = await machine();
			await packaged(on);
			await git(on.checkout, "checkout", "-q", "-B", "work", "origin/main");
			await held(on);
			await git(on.checkout, "commit", "-q", "-m", "no folder");
			const sha = await git(on.checkout, "rev-parse", "HEAD");

			const answered = await answer(on, gatesReading(PKG).lent, sha);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(
				`${sha} holds no folder ${PKG}, where the package is on main`,
			);
			expect(runs(on)).toBe(0);
		},
	);

	it("refuse a head that shares no commit with main, saying to rebase", async () => {
		const on = await machine();
		await packaged(on);
		await git(on.checkout, "checkout", "-q", "--orphan", "apart");
		await git(on.checkout, "commit", "-q", "-m", "apart");
		const sha = await git(on.checkout, "rev-parse", "HEAD");

		const answered = await answer(on, gatesReading(PKG).lent, sha);

		expect(answered.code, answered.said).toBe(1);
		expect(answered.said).toContain(
			`${sha} shares no commit with main, so what it changes under ${PKG} can't be told.`,
		);
		expect(answered.said).toContain(REBASE);
		expect(runs(on)).toBe(0);
	});

	it.each([
		[
			"main moved into the folder a file the head changes beside it",
			async (on: Machine) => {
				const sha = await committed(on, "work", {
					"elsewhere/moved.ts": `${FOLLOWED}export const changed = 1;\n`,
				});
				await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
				await git(
					on.checkout,
					"mv",
					"elsewhere/moved.ts",
					`${PKG}/lib/moved.ts`,
				);
				await landed(on, "main moves it in");
				return sha;
			},
		],
		[
			"the head moves into the folder a file main changed beside it",
			async (on: Machine) => {
				await git(on.checkout, "checkout", "-q", "-B", "work", "origin/main");
				await git(
					on.checkout,
					"mv",
					"elsewhere/moved.ts",
					`${PKG}/lib/moved.ts`,
				);
				await git(on.checkout, "commit", "-q", "-m", "the head moves it in");
				const sha = await git(on.checkout, "rev-parse", "HEAD");
				await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
				writeFileSync(
					join(on.checkout, "elsewhere/moved.ts"),
					`${FOLLOWED}export const changed = 1;\n`,
				);
				await git(on.checkout, "add", "elsewhere/moved.ts");
				await landed(on, "main changes it");
				return sha;
			},
		],
		[
			// The folder's own commits conflict here, one side changing what
			// the other took away, where the repository's merge is clean.
			"the head moved out of the folder a file main changed in it",
			async (on: Machine) => {
				await committed(on, "main", { [`${PKG}/lib/out.ts`]: FOLLOWED });
				await git(on.checkout, "push", "-q", "origin", "main");
				await git(on.checkout, "fetch", "-q", "origin");
				await git(on.checkout, "checkout", "-q", "-B", "work", "origin/main");
				await git(on.checkout, "mv", `${PKG}/lib/out.ts`, "elsewhere/out.ts");
				await git(on.checkout, "commit", "-q", "-m", "the head moves it out");
				const sha = await git(on.checkout, "rev-parse", "HEAD");
				await git(on.checkout, "checkout", "-q", "-B", "main", "origin/main");
				writeFileSync(
					join(on.checkout, PKG, "lib/out.ts"),
					`${FOLLOWED}export const changed = 1;\n`,
				);
				await git(on.checkout, "add", `${PKG}/lib/out.ts`);
				await landed(on, "main changes it");
				return sha;
			},
		],
	])(
		"refuse a head whose package lands other than as judged, where %s",
		async (_, crossed) => {
			const on = await machine();
			await packaged(on);
			await committed(on, "main", { "elsewhere/moved.ts": FOLLOWED });
			await git(on.checkout, "push", "-q", "origin", "main");
			await git(on.checkout, "fetch", "-q", "origin");
			const sha = await crossed(on);

			const answered = await answer(on, gatesReading(PKG).lent, sha);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(
				`${sha} merges with main to another ${PKG} than its own changes there make`,
			);
			expect(answered.said).toContain(REBASE);
			expect(runs(on)).toBe(0);
		},
	);

	it("judge a head that conflicts with main only beside the folder", async () => {
		const on = await machine();
		await packaged(on);
		const sha = await committed(on, "work", {
			"README.md": "the head's\n",
			[`${PKG}/lib/tidy.ts`]: "tidy\n",
		});
		await committed(on, "main", { "README.md": "main's\n" });
		await git(on.checkout, "push", "-q", "origin", "main");
		await git(on.checkout, "fetch", "-q", "origin");

		const answered = await answer(on, gatesReading(PKG).lent, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			`the check passed here at ${sha} (the folder`,
		);
	});

	it("judge alone a head that conflicts with main under the folder, as lent-check-gate.sh does with no folder named", async () => {
		const on = await machine();
		await packaged(on);
		const sha = await committed(on, "work", {
			[`${PKG}/lib/loaded.ts`]: "the head's\n",
		});
		await committed(on, "main", { [`${PKG}/lib/loaded.ts`]: "main's\n" });
		await git(on.checkout, "push", "-q", "origin", "main");
		await git(on.checkout, "fetch", "-q", "origin");

		const answered = await answer(on, gatesReading(PKG).lent, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			`the check passed here at ${sha} (the folder`,
		);
	});

	it.each([
		[
			"a name like the folder's but for its case",
			`${TWIN}/extensions/sly/index.ts`,
			`holds ${basename(TWIN)} beside or above ${PKG}`,
		],
		[
			"a node_modules folder above it",
			"Node_Modules/vitest/index.js",
			`holds Node_Modules beside or above ${PKG}`,
		],
		[
			"a .gitattributes above it that the head wrote",
			".gitattributes",
			`changes a .gitattributes above ${PKG}`,
		],
	])(
		"refuse a head that holds beside the folder %s, which reaches into it",
		async (_, path, refusal) => {
			const on = await machine();
			await packaged(on);
			// Tracked by the index alone, as a disk that folds case would
			// write a name like the folder's into the folder itself.
			await git(on.checkout, "checkout", "-q", "-B", "work", "origin/main");
			const blob = await git(on.checkout, "rev-parse", "origin/main:README.md");
			await git(
				on.checkout,
				"update-index",
				"--add",
				"--cacheinfo",
				`100644,${blob},${path}`,
			);
			await git(on.checkout, "commit", "-q", "-m", "beside the folder");
			const sha = await git(on.checkout, "rev-parse", "HEAD");

			const answered = await answer(on, gatesReading(PKG).lent, sha);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(`${sha} ${refusal}`);
			expect(answered.said).not.toContain("changes nothing beside");
			expect(runs(on)).toBe(0);
		},
	);

	it("judge a head that leaves main's own .gitattributes above the folder as it is", async () => {
		const on = await machine();
		await packaged(on);
		await committed(on, "main", { ".gitattributes": "*.md text\n" });
		await git(on.checkout, "push", "-q", "origin", "main");
		await git(on.checkout, "fetch", "-q", "origin");
		const sha = await moved(on, `${PKG}/lib/tidy.ts`);

		const answered = await answer(on, gatesReading(PKG).lent, sha);

		expect(answered.code, answered.said).toBe(0);
		expect(answered.said).toContain(
			`the check passed here at ${sha} (the folder`,
		);
	});

	it.each([
		[128, false],
		[129, true],
	])(
		"refuse where git can't merge to see what lands, ending %i, showing what git said",
		async (ended, old) => {
			const on = await machine();
			await packaged(on);
			const sha = await moved(on, `${PKG}/lib/tidy.ts`);
			const standIn = join(on.state, "git-that-merges-nothing");
			mkdirSync(standIn);
			program(
				standIn,
				"git",
				`PATH="\${PATH#*:}"\ncase " $* " in *" merge-tree "*) echo "fatal: the stand-in merges nothing" >&2; exit ${ended} ;; esac\nexec git "$@"`,
			);

			const answered = await answer(
				on,
				gatesReading(PKG).lent,
				sha,
				undefined,
				{
					PATH: `${standIn}:${on.bin}:${process.env.PATH ?? ""}`,
				},
			);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain("fatal: the stand-in merges nothing");
			expect(answered.said).toContain(
				`git couldn't merge ${sha} with main to see what lands under ${PKG} (it ended ${ended}); above says why.`,
			);
			expect(
				answered.said.includes("That merge needs git 2.38"),
				answered.said,
			).toBe(old);
			expect(runs(on)).toBe(0);
		},
	);

	/** A keeper that says it holds a passing run of whatever it is asked. */
	function keeperThatPasses(on: Machine): string {
		const asked = `${on.runs}.keeper`;
		program(
			on.bin,
			"nix-offload",
			`echo "$*" >> "${asked}"\necho passed\nexit 0`,
		);
		return asked;
	}

	const GATES = [
		["lent-check-gate.sh", "lent", "lib/tidy.ts", "a check a keeper kept"],
		[
			"host-gate.sh",
			"host",
			"host/engine/engine.ts",
			"a run of test:host a keeper kept",
		],
	] as const;

	it.each(GATES)(
		"take no keeper's run in %s, off a room, as none is the folder's, and ask for none",
		async (_, gate, file, refusal) => {
			const on = await machine();
			const keeper = keeperThatPasses(on);
			await packaged(on);
			const sha = await moved(on, `${PKG}/${file}`);
			const gates = gatesReading(PKG);

			const answered = await answer(on, gates[gate], sha, KESTREL);

			expect(answered.code, answered.said).toBe(1);
			expect(answered.said).toContain(
				`off a cloud room only ${refusal} could pass ${sha}, and one would be of the repository's top, not of ${PKG}`,
			);
			expect(answered.said).toContain(`bash ${gates.whole} ${sha}`);
			expect(existsSync(keeper), "the keeper was asked").toBe(false);
			expect(runs(on)).toBe(0);
		},
	);

	it.each(GATES)(
		"run %s's own check on a room whose keeper holds a pass, and ask it nothing",
		async (_, gate, file) => {
			const on = await machine();
			const keeper = keeperThatPasses(on);
			await packaged(on);
			const sha = await moved(on, `${PKG}/${file}`);

			const answered = await answer(on, gatesReading(PKG)[gate], sha);

			expect(answered.code, answered.said).toBe(0);
			expect(answered.said).toContain(`passed here at ${sha} (the folder`);
			expect(existsSync(keeper), "the keeper was asked").toBe(false);
			expect(runs(on)).toBe(1);
		},
	);
}

describe.each([folderRead(), `kept/${folderRead()}`])(
	"the gates where the package is the folder %s of origin's repository",
	folderGates,
);
