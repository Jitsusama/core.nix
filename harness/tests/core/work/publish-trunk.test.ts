/**
 * A push stopped on its own machine, as a hook stops one: the remote's
 * trunk is brought in where the tree lacked its tip and the push is
 * tried once more, and a push the remote itself answered, or never
 * took, is left as it was refused.
 */

import { describe, expect, it } from "vitest";
import type { Exec, ExecResult } from "../../../lib/core/exec/index.ts";
import { createGitPublisher } from "../../../lib/core/work/publish.ts";

const TREE = "/trees/topic";

/** What git says of a push a hook stopped: the hook's words, then its own. */
const HOOK_REFUSED: ExecResult = {
	code: 1,
	stdout: "",
	stderr:
		"hook: refused, 1 finding\nerror: failed to push some refs to 'github.com:someone/repo'\n",
};

/** A push that went. */
const WENT: ExecResult = { code: 0, stdout: "", stderr: "To github.com\n" };

/**
 * A tree on `topic`, never pushed, with an origin remote, whose pushes
 * end as `pushes` say, in order; answers the exec and each push's
 * words. Where `kept` is given, the tree keeps it as what origin
 * holds of `topic`.
 */
function pushing(
	pushes: readonly ExecResult[],
	kept?: string,
): {
	exec: Exec;
	pushed: string[];
} {
	const pushed: string[] = [];
	const exec: Exec = async (_command, args) => {
		const said = (stdout: string): ExecResult => ({
			code: 0,
			stdout,
			stderr: "",
		});
		if (args.includes("--abbrev-ref")) return said("topic\n");
		if (args.includes("remote") && args.length === 3) return said("origin\n");
		if (kept !== undefined && args.includes("refs/remotes/origin/topic")) {
			return said(`${kept}\n`);
		}
		if (args.includes("push")) {
			pushed.push(args.join(" "));
			return pushes[pushed.length - 1] ?? WENT;
		}
		return { code: 1, stdout: "", stderr: "" };
	};
	return { exec, pushed };
}

/** A trunk bringer answering `brought`, and what it was asked. */
function bringer(brought: string | undefined): {
	trunk: (tree: string, remote: string) => Promise<string | undefined>;
	asked: string[];
} {
	const asked: string[] = [];
	return {
		asked,
		trunk: async (tree, remote) => {
			asked.push(`${tree} ${remote}`);
			return brought;
		},
	};
}

describe("publishing a branch whose push was stopped on this machine", () => {
	it("pushes once more where the remote's trunk was brought in, and says so", async () => {
		const { exec, pushed } = pushing([HOOK_REFUSED, WENT]);
		const { trunk, asked } = bringer("main");

		const outcome = await createGitPublisher({ exec, trunk }).push(TREE);

		expect(asked).toEqual([`${TREE} origin`]);
		expect(pushed).toHaveLength(2);
		expect(pushed[1]).toBe(pushed[0]);
		expect(outcome).toMatchObject({
			kind: "published",
			branch: "topic",
			tracked: true,
			trunkBrought: "main",
		});
	});

	it("names at the second try the lease a replace read before the first, which the trunk's fetch can't move", async () => {
		const kept = "1111111111111111111111111111111111111111";
		const { exec, pushed } = pushing([HOOK_REFUSED, WENT], kept);
		const { trunk } = bringer("topic");

		await createGitPublisher({ exec, trunk }).push(TREE, { replace: true });

		expect(pushed[0]).toContain(" --force-with-lease ");
		expect(pushed[1]).toContain(
			` --force-with-lease=refs/heads/topic:${kept} `,
		);
	});

	it("lets the refusal stand where the tree held the trunk's tip", async () => {
		const { exec, pushed } = pushing([HOOK_REFUSED]);
		const { trunk } = bringer(undefined);

		const outcome = await createGitPublisher({ exec, trunk }).push(TREE);

		expect(pushed).toHaveLength(1);
		expect(outcome).toEqual({
			kind: "refused",
			branch: "topic",
			reason: HOOK_REFUSED.stderr.trim(),
		});
	});

	it("says both tries where the second is refused too, and tries no third", async () => {
		const again: ExecResult = {
			...HOOK_REFUSED,
			stderr: "hook: still no\nerror: failed to push some refs to 'there'\n",
		};
		const { exec, pushed } = pushing([HOOK_REFUSED, again]);
		const { trunk, asked } = bringer("main");

		const outcome = await createGitPublisher({ exec, trunk }).push(TREE);

		expect(pushed).toHaveLength(2);
		expect(asked).toHaveLength(1);
		expect(outcome).toEqual({
			kind: "refused",
			branch: "topic",
			reason:
				"topic was not pushed. A first push was stopped on this machine, so origin's main, whose tip this tree lacked, was fetched and the push tried again:\n\nhook: still no\nerror: failed to push some refs to 'there'",
		});
	});

	it.each([
		[
			"rejected it as behind",
			" ! [rejected]        topic -> topic (non-fast-forward)\nerror: failed to push some refs to 'there'\n",
		],
		[
			"rejected it by its own rule",
			" ! [remote rejected] topic -> topic (protected branch hook declined)\nerror: failed to push some refs to 'there'\n",
		],
		[
			"found its lease stale",
			" ! [rejected] topic -> topic (stale info)\nerror: failed to push some refs to 'there'\n",
		],
		[
			"hung up part-way",
			"fatal: the remote end hung up unexpectedly\nerror: failed to push some refs to 'there'\n",
		],
		[
			"was never reached",
			"fatal: unable to access 'https://example.invalid/repo/': Could not resolve host: example.invalid\n",
		],
		[
			"took no sign-in",
			"remote: Invalid username or token.\nfatal: Authentication failed for 'https://example.invalid/repo/'\n",
		],
	])("asks for no trunk where the remote %s", async (_how, stderr) => {
		const { exec, pushed } = pushing([{ code: 1, stdout: "", stderr }]);
		const { trunk, asked } = bringer("main");

		const outcome = await createGitPublisher({ exec, trunk }).push(TREE);

		expect(asked).toEqual([]);
		expect(pushed).toHaveLength(1);
		expect(outcome.kind).toBe("refused");
	});

	it("asks for no trunk where the remote's host refused this machine, which the person's own pushes for", async () => {
		const { exec, pushed } = pushing([
			{
				code: 128,
				stdout: "",
				stderr:
					"remote: The repository owner has an IP allow list enabled, and 192.0.2.7 is not permitted to access this repository.\nfatal: unable to access 'https://github.com/someone/repo/': The requested URL returned error: 403\n",
			},
		]);
		const { trunk, asked } = bringer("main");

		const outcome = await createGitPublisher({
			exec,
			trunk,
			home: async () => ({ kind: "sent", road: "asked of the desk" }),
		}).push(TREE);

		expect(asked).toEqual([]);
		expect(pushed).toHaveLength(1);
		expect(outcome).toMatchObject({
			kind: "published",
			byHome: "asked of the desk",
		});
	});

	it("asks for no trunk where the push went", async () => {
		const { exec } = pushing([WENT]);
		const { trunk, asked } = bringer("main");

		const outcome = await createGitPublisher({ exec, trunk }).push(TREE);

		expect(asked).toEqual([]);
		expect(outcome).not.toHaveProperty("trunkBrought");
	});
});
