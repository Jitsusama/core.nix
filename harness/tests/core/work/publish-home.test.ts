/**
 * A push the remote's host refuses by this machine's address goes by
 * the person's own machine.
 *
 * Git's own push is tried first and is what says the host refuses the
 * machine; only then is the other machine asked, with the push as it
 * was read before git ran. Any other refusal of git's stays git's.
 * Git and the other machine are both stand-ins here; what crosses and
 * what lands is `tests/core/review/posting/home/push-at-home.test.ts`'s.
 */

import { describe, expect, it } from "vitest";
import type { Exec } from "../../../lib/core/exec/index.ts";
import { createGitPublisher } from "../../../lib/core/work/publish.ts";
import type { RoadPush } from "../../../lib/core/work/push-road.ts";

const TREE = "/trees/topic";
const HEAD = "1111111111111111111111111111111111111111";
const OLD = "2222222222222222222222222222222222222222";

/** What git says of a push to a host that lists the addresses it answers. */
const MACHINE_REFUSED =
	"remote: The repository owner has an IP allow list enabled, and 192.0.2.7 is not permitted to access this repository.\nfatal: unable to access 'https://github.com/harbour/quay/': The requested URL returned error: 403";

/** A checkout on `topic` at `HEAD`, whose push git answers with `pushSaid`. */
function checkout(pushSaid: string) {
	const calls: string[][] = [];
	const answers: [string, string][] = [
		["--abbrev-ref HEAD", "topic"],
		["branch.topic.remote", "origin"],
		["branch.topic.merge", "refs/heads/topic"],
		["refs/remotes/origin/topic", OLD],
		["refs/heads/topic", HEAD],
		["remote.origin.fetch", "+refs/heads/*:refs/remotes/origin/*"],
	];
	const exec: Exec = async (_command, args) => {
		calls.push(args);
		const said = args.join(" ");
		if (args.includes("push")) {
			return { code: 128, stdout: "", stderr: pushSaid };
		}
		const known = answers.find(([part]) => said.includes(part))?.[1];
		const stdout = known ?? (args.at(-1) === "remote" ? "origin" : "");
		return { code: 0, stdout: `${stdout}\n`, stderr: "" };
	};
	return { exec, calls };
}

/** The other machine, faring as `fared` and keeping what it was asked. */
function home(
	fared: { kind: "sent"; road: string } | { kind: "refused"; reason: string },
) {
	const asked: RoadPush[] = [];
	return {
		asked,
		home: async (push: RoadPush) => {
			asked.push(push);
			return fared;
		},
	};
}

const SENT = {
	kind: "sent",
	road: "mycelium act branch-push --on kestrel",
} as const;

describe("a push the remote's host refuses by this machine's address", () => {
	it("is asked of the person's own machine, and said as published by it", async () => {
		const { exec, calls } = checkout(MACHINE_REFUSED);
		const other = home(SENT);

		const outcome = await createGitPublisher({ exec, ...other }).push(TREE);

		expect(outcome).toEqual({
			kind: "published",
			branch: "topic",
			remote: "origin",
			tracked: false,
			replaced: false,
			byHome: SENT.road,
		});
		expect(other.asked).toEqual([
			{
				treePath: TREE,
				remote: "origin",
				branch: "topic",
				pushing: HEAD,
				replace: false,
				lease: undefined,
			},
		]);
		expect(
			calls.some((args) => args.includes("update-ref") && args.includes(HEAD)),
			"the tree keeps what the remote now holds",
		).toBe(true);
	});

	it("hands that machine the lease a replace was read with", async () => {
		const { exec } = checkout(MACHINE_REFUSED);
		const other = home(SENT);

		const outcome = await createGitPublisher({ exec, ...other }).push(TREE, {
			replace: true,
		});

		expect(outcome).toMatchObject({ kind: "published", replaced: true });
		expect(other.asked).toMatchObject([{ replace: true, lease: OLD }]);
	});

	it("is refused in that machine's words where it pushed nothing", async () => {
		const { exec } = checkout(MACHINE_REFUSED);
		const other = home({
			kind: "refused",
			reason: "The person's own machine does not make the push.",
		});

		expect(await createGitPublisher({ exec, ...other }).push(TREE)).toEqual({
			kind: "refused",
			branch: "topic",
			reason: "The person's own machine does not make the push.",
		});
	});

	it("stays git's to refuse where the host answered and said no", async () => {
		const { exec } = checkout(" ! [rejected] topic -> topic (fetch first)");
		const other = home(SENT);

		const outcome = await createGitPublisher({ exec, ...other }).push(TREE);

		expect(outcome.kind).toBe("refused");
		expect(other.asked).toEqual([]);
	});
});
