/**
 * A snapshot whose cut failed is asked of the machine that made this
 * one only where the repository's host refuses this machine by its
 * address; any other failure stands as it was.
 *
 * On 17 December no session on a machine such a host refuses could
 * read a commit of its repositories: the fetch was refused with the
 * right sign-in, and the cut then failed on a commit git had not got.
 */

import { describe, expect, it } from "vitest";
import { snapshotCameHome } from "../../../extensions/work-integration/tools/snapshot-home.ts";
import type { Exec } from "../../../lib/core/exec/index.ts";
import type { HomeRoad } from "../../../lib/core/web/at-home.ts";
import type { TreeRequest } from "../../../lib/core/work/tree.ts";

const COMMIT = "0123456789abcdef0123456789abcdef01234567";

const SNAPSHOT: TreeRequest = {
	intent: "snapshot",
	repo: { key: "github:harbour/quay" },
	purpose: "read-it",
	commit: COMMIT,
};

/** What git says of a host that lists the addresses it answers. */
const MACHINE_REFUSED =
	"remote: The repository owner has an IP allow list enabled, and 192.0.2.7 is not permitted to access this repository.";

/** A machine whose git answers a look at the remote as `looked`. */
function machine(looked: { code: number; stderr?: string }) {
	const ran: string[][] = [];
	const exec: Exec = async (_command, args) => {
		ran.push(args);
		return { stdout: "", stderr: "", ...looked };
	};
	const asked: (readonly string[])[] = [];
	const road: HomeRoad = {
		home: async () => "kestrel",
		acts: async (words) => {
			asked.push(words);
			return { code: 5, stdout: "", stderr: "pi-commit-carry-at-home: no" };
		},
	};
	const came = (request: TreeRequest = SNAPSHOT, env: NodeJS.ProcessEnv = {}) =>
		snapshotCameHome(exec, request, undefined, env, road);
	return { came, ran, asked };
}

describe("a snapshot whose cut failed", () => {
	it("is asked of the other machine where the host refuses this one", async () => {
		const { came, ran, asked } = machine({
			code: 128,
			stderr: MACHINE_REFUSED,
		});

		const went = await came(SNAPSHOT, { PI_SANDBOX: "strict" });

		expect(went).toMatchObject({ kind: "refused" });
		expect(went?.kind === "refused" ? went.reason : "").toContain(
			`the fetch of ${COMMIT} of harbour/quay`,
		);
		expect(ran[0]).toEqual([
			"ls-remote",
			"--heads",
			"https://github.com/harbour/quay.git",
			"HEAD",
		]);
		expect(asked, "a strict session asks no act").toEqual([]);
	});

	it("says a session at no hypha's tip has nowhere for the commit to land", async () => {
		const { came, asked } = machine({ code: 128, stderr: MACHINE_REFUSED });

		const went = await came(SNAPSHOT, { TMPDIR: "/nowhere/of/a/hypha" });

		expect(went?.kind === "refused" ? went.reason : "").toContain(
			"this session extends no hypha",
		);
		expect(asked).toEqual([]);
	});

	it.each([
		["the host answers this machine", { code: 0 }],
		[
			"the host could not be reached",
			{ code: 128, stderr: "fatal: unable to access: Could not resolve host" },
		],
	])("stands as it failed where %s", async (_what, looked) => {
		const { came, asked } = machine(looked);

		expect(await came()).toBeUndefined();
		expect(asked).toEqual([]);
	});

	it("asks nothing of a worktree's cut, or of a repository whose key spells no remote", async () => {
		const { came, ran } = machine({ code: 128, stderr: MACHINE_REFUSED });
		const worktree: TreeRequest = {
			intent: "worktree",
			repo: SNAPSHOT.repo,
			purpose: "fix-it",
			branch: "ada/fix",
		};

		expect(await came(worktree)).toBeUndefined();
		expect(await came({ ...SNAPSHOT, repo: { key: "quay" } })).toBeUndefined();
		expect(ran).toEqual([]);
	});
});
