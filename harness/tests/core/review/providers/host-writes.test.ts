/**
 * Where a write to a code host runs: in the first checkout a machine
 * can name whose origin is the repository written to, and as it always
 * did where it names none, the failure then saying how to give one.
 */

import { describe, expect, it } from "vitest";
import type { ExecResult } from "../../../../lib/core/exec/index.ts";
import {
	hostWritesIn,
	type RepoLocator,
	writesAnywhere,
} from "../../../../lib/core/review/index.ts";

const repo: RepoLocator = { key: "github:Harbour/wharf" };

const OK: ExecResult = { code: 0, stdout: "{}", stderr: "" };

/** A machine whose folders have the origins `origins` names. */
function machine(
	origins: Record<string, string>,
	places: readonly (readonly string[])[],
	gh: ExecResult = OK,
) {
	const ran: { words: string; cwd: string | undefined }[] = [];
	const asked: number[] = [];
	const writes = hostWritesIn({
		run: async (command, args, cwd) => {
			ran.push({ words: [command, ...args].join(" "), cwd });
			if (command !== "git") return gh;
			const origin = origins[args[1] ?? ""];
			return origin === undefined
				? { code: 128, stdout: "", stderr: "not a git repository" }
				: { code: 0, stdout: `${origin}\n`, stderr: "" };
		},
		places: places.map((found, at) => async () => {
			asked.push(at);
			return found;
		}),
		refusesMutations: async () => false,
	});
	return { writes, ran, asked };
}

const WRITE = ["api", "--method", "POST", "repos/Harbour/wharf/pulls"];

describe("where a write to a host runs", () => {
	it("runs in the first place named whose origin is the repository", async () => {
		const { writes, ran, asked } = machine(
			{
				"/fork": "https://github.com/wren/wharf.git",
				"/tree": "git@github.com:harbour/Wharf.git",
				"/kept": "https://github.com/Harbour/wharf",
			},
			[["/fork"], ["/tree"], ["/kept"]],
		);

		const exec = await writes.execFor(repo);
		await exec("gh", WRITE);

		expect(ran.at(-1)).toEqual({
			words: `gh ${WRITE.join(" ")}`,
			cwd: "/tree",
		});
		// The machine's kept checkout is not looked for once a tree answers.
		expect(asked).toEqual([0, 1]);
	});

	it("passes over a folder that is no checkout, or whose origin is another's", async () => {
		const { writes, ran } = machine(
			{
				"/other": "https://github.com/Harbour/harbour.git",
				"/kept": "ssh://git@github.com/Harbour/wharf",
			},
			[["/gone", "/other"], ["/kept"]],
		);

		await (await writes.execFor(repo))("gh", WRITE);

		expect(ran.at(-1)?.cwd).toBe("/kept");
		expect(
			ran
				.filter(({ words }) => words.startsWith("git"))
				.map(({ words }) => words),
		).toEqual([
			"git -C /gone remote get-url origin",
			"git -C /other remote get-url origin",
			"git -C /kept remote get-url origin",
		]);
	});

	it("runs as it always did where no place holds a checkout of it", async () => {
		const { writes, ran } = machine({}, [[], []]);

		const answered = await (await writes.execFor(repo))("gh", WRITE);

		expect(answered).toEqual(OK);
		expect(ran).toEqual([{ words: `gh ${WRITE.join(" ")}`, cwd: undefined }]);
	});

	it("says how to give a checkout where such a write fails unanswered by the host", async () => {
		const { writes } = machine({}, [[]], {
			code: 1,
			stdout: "",
			stderr: "refused: not in a checkout\n",
		});

		const answered = await (await writes.execFor(repo))("gh", WRITE);

		expect(answered.code).toBe(1);
		expect(answered.stderr).toBe(
			"refused: not in a checkout\nThis machine found no checkout of github:Harbour/wharf to run that in, so it ran where pi does: of the checkout the call named, the one its review settings name, this session's trees and the folders its settings name as homes of repositories, git said of none that its origin is that repository. If its host program refused the write for where it ran, give it a checkout and ask again: name one with `repo`, or cut a tree of it with `work tree`.",
		);
	});

	it.each([
		[
			"the host answered with a body and no status",
			'{"errors":[{"type":"NOT_FOUND"}]}',
			"gh: Could not resolve to a node",
		],
		["the host was never reached", "", "error connecting to api.github.com"],
		["the call was killed and said nothing", "", ""],
	])("adds nothing where %s", async (_what, stdout, stderr) => {
		const failed = { code: 1, stdout, stderr };
		const { writes } = machine({}, [[]], failed);

		expect(await (await writes.execFor(repo))("gh", WRITE)).toEqual(failed);
	});

	it("takes a place that can't be read as holding none", async () => {
		const ran: (string | undefined)[] = [];
		const writes = hostWritesIn({
			run: async (command, _args, cwd) => {
				if (command === "gh") ran.push(cwd);
				return {
					code: 0,
					stdout: "https://github.com/Harbour/wharf",
					stderr: "",
				};
			},
			places: [
				async () => {
					throw new Error("records unreadable");
				},
				async () => ["/kept"],
			],
			refusesMutations: async () => false,
		});

		await (await writes.execFor(repo))("gh", WRITE);

		expect(ran).toEqual(["/kept"]);
	});

	it("walks the places once for a run of writes to one repository", async () => {
		const { writes, ran, asked } = machine(
			{ "/kept": "https://github.com/Harbour/wharf" },
			[[], ["/kept"]],
		);

		await (await writes.execFor(repo))("gh", WRITE);
		await (await writes.execFor(repo))("gh", WRITE);

		expect(asked).toEqual([0, 1]);
		expect(ran.filter((each) => each.words.startsWith("gh"))).toEqual([
			{ words: `gh ${WRITE.join(" ")}`, cwd: "/kept" },
			{ words: `gh ${WRITE.join(" ")}`, cwd: "/kept" },
		]);
	});

	it("adds nothing where the host itself answered the write", async () => {
		const failed = {
			code: 1,
			stdout: '{"message":"Validation Failed"}',
			stderr: "gh: Validation Failed (HTTP 422)",
		};
		const { writes } = machine({}, [[]], failed);

		expect(await (await writes.execFor(repo))("gh", WRITE)).toEqual(failed);
	});

	it("runs a repository whose key spells no remote as it always did", async () => {
		const { writes, ran } = machine({ "/tree": "https://example.com/a/b" }, [
			["/tree"],
		]);

		await (await writes.execFor({ key: "local:/tree" }))("gh", WRITE);

		expect(ran).toEqual([{ words: `gh ${WRITE.join(" ")}`, cwd: undefined }]);
	});
});

describe("a caller that names no machine's way", () => {
	it("writes through its one exec and takes mutations", async () => {
		const seen: string[] = [];
		const writes = writesAnywhere(async (command, args) => {
			seen.push([command, ...args].join(" "));
			return OK;
		});

		await (await writes.execFor(repo))("gh", WRITE);

		expect(seen).toEqual([`gh ${WRITE.join(" ")}`]);
		expect(
			await writes.refusesMutations(),
			"a caller that names no machine's way takes mutations",
		).toBe(false);
	});
});
