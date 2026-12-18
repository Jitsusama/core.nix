/**
 * Bringing a remote's trunk into a tree that lacks its tip: what is
 * asked of the remote, when the trunk is fetched and when it is left.
 */

import { describe, expect, it } from "vitest";
import { createTrunkBringer } from "../../../lib/core/work/trunk-held.ts";
import { fakeExec, type Reply } from "../../support/fake-exec.ts";

const TREE = "/trees/topic";
const TIP = "4b8f828de49c427c5b5f6c744ea9dc8c0759e710";

/** The remote saying its HEAD names `trunk`, at {@link TIP}. */
function headNames(trunk: string): Reply {
	return {
		when: ["ls-remote", "--symref", "origin", "HEAD"],
		stdout: `ref: refs/heads/${trunk}\tHEAD\n${TIP}\tHEAD\n`,
	};
}

/** The tree lacking the trunk's tip. */
const lacked: Reply = { when: ["cat-file", "-e"], code: 1 };

/** The tree holding the trunk's tip. */
const held: Reply = { when: ["cat-file", "-e"] };

/** The calls that ran git's `word`, each as its words. */
function ran(calls: { args: string[] }[], word: string): string[] {
	return calls
		.filter((call) => call.args.includes(word))
		.map((call) => call.args.join(" "));
}

describe("bringing a remote's trunk in", () => {
	it("fetches the branch the remote's HEAD names where the tree lacks its tip", async () => {
		const { exec, calls } = fakeExec([
			headNames("trunk"),
			lacked,
			{ when: ["fetch"] },
		]);

		const brought = await createTrunkBringer({ exec })(TREE, "origin");

		expect(brought).toBe("trunk");
		expect(calls.find((call) => call.args.includes("cat-file"))?.args).toEqual([
			"-C",
			TREE,
			"--no-lazy-fetch",
			"cat-file",
			"-e",
			`${TIP}^{commit}`,
		]);
		expect(
			calls.find((call) => call.args.includes("fetch"))?.args.slice(-6),
		).toEqual([
			"fetch",
			"-q",
			"--no-tags",
			"--",
			"origin",
			"+refs/heads/trunk:refs/remotes/origin/trunk",
		]);
	});

	it("fetches nothing where the tree holds the trunk's tip", async () => {
		const { exec, calls } = fakeExec([headNames("main"), held]);

		const brought = await createTrunkBringer({ exec })(TREE, "origin");

		expect(brought).toBeUndefined();
		expect(ran(calls, "fetch")).toEqual([]);
	});

	it("fetches nothing where the remote can't be read", async () => {
		const { exec, calls } = fakeExec([{ when: ["ls-remote"], code: 128 }]);

		const brought = await createTrunkBringer({ exec })(TREE, "origin");

		expect(brought).toBeUndefined();
		expect(ran(calls, "fetch")).toEqual([]);
	});

	it("fetches nothing where the remote's HEAD names no branch", async () => {
		const { exec, calls } = fakeExec([
			{ when: ["ls-remote"], stdout: `${TIP}\tHEAD\n` },
			lacked,
		]);

		const brought = await createTrunkBringer({ exec })(TREE, "origin");

		expect(brought).toBeUndefined();
		expect(ran(calls, "fetch")).toEqual([]);
	});

	it.each([
		["opens with a dash", "-upload-pack=x"],
		["holds a mark a branch's name has no need of", "main;echo"],
		["holds a colon, as a refspec's two sides do", "main:refs/heads/else"],
	])(
		"fetches nothing where the name the remote gives %s",
		async (_how, name) => {
			const { exec, calls } = fakeExec([
				headNames(name),
				lacked,
				{ when: ["fetch"] },
			]);

			const brought = await createTrunkBringer({ exec })(TREE, "origin");

			expect(brought).toBeUndefined();
			expect(ran(calls, "fetch")).toEqual([]);
		},
	);

	it("answers nothing where the fetch fails", async () => {
		const { exec } = fakeExec([
			headNames("main"),
			lacked,
			{ when: ["fetch"], code: 128 },
		]);

		expect(await createTrunkBringer({ exec })(TREE, "origin")).toBeUndefined();
	});

	it("asks the remote nothing in a checkout whose fetches are ruled", async () => {
		const { exec, calls } = fakeExec([
			{ when: ["--git-common-dir"], stdout: "/src/heavy/.git\n" },
			headNames("main"),
			lacked,
			{ when: ["fetch"] },
		]);
		const asked: string[] = [];

		const brought = await createTrunkBringer({
			exec,
			ruled: async (gitDir) => {
				asked.push(gitDir);
				return true;
			},
		})(TREE, "origin");

		expect(brought).toBeUndefined();
		expect(asked).toEqual(["/src/heavy/.git"]);
		expect(ran(calls, "ls-remote")).toEqual([]);
	});

	it("asks the remote nothing where git can't place the checkout to read its rule", async () => {
		const { exec, calls } = fakeExec([
			{ when: ["--git-common-dir"], code: 128 },
			headNames("main"),
			lacked,
			{ when: ["fetch"] },
		]);

		const brought = await createTrunkBringer({
			exec,
			ruled: async () => false,
		})(TREE, "origin");

		expect(brought).toBeUndefined();
		expect(ran(calls, "ls-remote")).toEqual([]);
	});

	it("brings the trunk in where the checkout names no fetch rule", async () => {
		const { exec } = fakeExec([
			{ when: ["--git-common-dir"], stdout: "/src/light/.git\n" },
			headNames("main"),
			lacked,
			{ when: ["fetch"] },
		]);

		const brought = await createTrunkBringer({
			exec,
			ruled: async () => false,
		})(TREE, "origin");

		expect(brought).toBe("main");
	});
});
