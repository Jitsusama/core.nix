/**
 * A push the remote's host never took up, by refusing the connection
 * or answering its first ask that it was failing: the same push is
 * made again, spaced, and says how many tries were turned away, and a
 * push that ended any other way is left as it ended.
 */

import { describe, expect, it } from "vitest";
import type { Exec, ExecResult } from "../../../lib/core/exec/index.ts";
import { createGitPublisher } from "../../../lib/core/work/publish.ts";
import { reachedLate, unreached } from "../../../lib/core/work/unreached.ts";

const TREE = "/trees/topic";

/** The waits before the second, third, fourth and fifth tries. */
const WAITS = [1000, 2000, 4000, 8000];

/** A failed push that said `stderr`. */
const failed = (stderr: string): ExecResult => ({
	code: 128,
	stdout: "",
	stderr,
});

/** What git says of a connection its host refused, as curl 8 words it. */
const REFUSED = failed(
	"fatal: unable to access 'https://host.example/someone/repo.git/': Failed to connect to host.example port 443 after 28 ms: Could not connect to server\n",
);

/** What git says of a first ask the host answered 503. */
const BROKE = failed(
	"fatal: unable to access 'https://host.example/someone/repo.git/': The requested URL returned error: 503\n",
);

/** A push that went. */
const WENT: ExecResult = { code: 0, stdout: "", stderr: "To host.example\n" };

/**
 * A tree on `topic`, never pushed, with an origin remote, whose pushes
 * end as `pushes` say, in order, and then go; answers the exec, each
 * push's words and each wait asked between them.
 */
function pushing(pushes: readonly ExecResult[]): {
	exec: Exec;
	pushed: string[];
	waited: number[];
	waits: (ms: number) => Promise<void>;
} {
	const pushed: string[] = [];
	const waited: number[] = [];
	const exec: Exec = async (_command, args) => {
		const said = (stdout: string): ExecResult => ({
			code: 0,
			stdout,
			stderr: "",
		});
		if (args.includes("--abbrev-ref")) return said("topic\n");
		if (args.includes("remote") && args.length === 3) return said("origin\n");
		if (args.includes("push")) {
			pushed.push(args.join(" "));
			return pushes[pushed.length - 1] ?? WENT;
		}
		return { code: 1, stdout: "", stderr: "" };
	};
	return {
		exec,
		pushed,
		waited,
		waits: async (ms) => {
			waited.push(ms);
		},
	};
}

describe("publishing a branch whose remote's host never took the push up", () => {
	it("makes the same push again after a wait, and says how many tries were turned away", async () => {
		const { exec, pushed, waited, waits } = pushing([REFUSED, BROKE, WENT]);

		const outcome = await createGitPublisher({ exec, waits }).push(TREE);

		expect(pushed).toHaveLength(3);
		expect(pushed[1]).toBe(pushed[0]);
		expect(pushed[2]).toBe(pushed[0]);
		expect(waited).toEqual(WAITS.slice(0, 2));
		expect(outcome).toMatchObject({
			kind: "published",
			branch: "topic",
			tracked: true,
			turnedAway: 2,
		});
	});

	it("says nothing of tries where the first push went", async () => {
		const { exec, pushed, waited, waits } = pushing([WENT]);

		const outcome = await createGitPublisher({ exec, waits }).push(TREE);

		expect(pushed).toHaveLength(1);
		expect(waited).toEqual([]);
		expect(outcome).not.toHaveProperty("turnedAway");
	});

	it("stops once every wait is spent, and says that nothing reached the remote", async () => {
		const every = WAITS.length + 1;
		const { exec, pushed, waited, waits } = pushing(
			Array.from({ length: every + 1 }, () => REFUSED),
		);

		const outcome = await createGitPublisher({ exec, waits }).push(TREE);

		expect(pushed).toHaveLength(every);
		expect(waited).toEqual(WAITS);
		expect(outcome).toEqual({
			kind: "refused",
			branch: "topic",
			reason: `The remote's host never took the push up: it turned away each of ${every} tries over 15 seconds, by refusing the connection or answering that it was failing, before anything was sent. Nothing reached the remote, and neither the branch nor the sign-in is at fault. A host may turn away a share of what comes from an address many machines leave by, so the same push may go a little later. Git said last:\n\n${REFUSED.stderr.trim()}`,
		});
	});

	it("says a later try's own refusal as git said it, and tries no more", async () => {
		const rejected = failed(
			" ! [rejected]        topic -> topic (fetch first)\nerror: failed to push some refs to 'https://host.example/someone/repo.git'\n",
		);
		const { exec, pushed, waited, waits } = pushing([REFUSED, rejected]);

		const outcome = await createGitPublisher({ exec, waits }).push(TREE);

		expect(pushed).toHaveLength(2);
		expect(waited).toHaveLength(1);
		expect(outcome.kind).toBe("refused");
		expect(outcome).not.toHaveProperty("turnedAway");
		expect(outcome.kind === "refused" ? outcome.reason : "").not.toContain(
			"never took the push up",
		);
	});

	it.each([
		[
			"a connection that timed out",
			"fatal: unable to access 'https://host.example/r.git/': Failed to connect to host.example port 443 after 130001 ms: Timeout was reached\n",
		],
		[
			"a sign-in the host refused",
			"remote: Invalid username or token.\nfatal: Authentication failed for 'https://host.example/r.git/'\n",
		],
		[
			"a status of the asker's own fault",
			"fatal: unable to access 'https://host.example/r.git/': The requested URL returned error: 403\n",
		],
		[
			"a push that broke with its commits on their way",
			"error: RPC failed; HTTP 503 curl 22 The requested URL returned error: 503\nsend-pack: unexpected disconnect while reading sideband packet\nfatal: the remote end hung up unexpectedly\n",
		],
		[
			"a name that resolved to nothing",
			"fatal: unable to access 'https://host.example/r.git/': Could not resolve host: host.example\n",
		],
	])("makes no second push after %s", async (_what, stderr) => {
		const { exec, pushed, waited, waits } = pushing([failed(stderr)]);

		const outcome = await createGitPublisher({ exec, waits }).push(TREE);

		expect(pushed).toHaveLength(1);
		expect(waited).toEqual([]);
		expect(outcome).toEqual({
			kind: "refused",
			branch: "topic",
			reason: stderr.trim(),
		});
	});
});

describe("a push its host never took up, by git's words", () => {
	it.each([
		["curl 8's refusal", REFUSED.stderr],
		[
			"an older curl's refusal",
			"fatal: unable to access 'https://host.example/r.git/': Failed to connect to host.example port 443: Connection refused\n",
		],
		[
			"ssh's refusal",
			"ssh: connect to host host.example port 22: Connection refused\nfatal: Could not read from remote repository.\n",
		],
		["a first ask answered 503", BROKE.stderr],
		[
			"a first ask answered 502",
			"fatal: unable to access 'https://host.example/r.git/': The requested URL returned error: 502\n",
		],
	])("reads %s as one", (_what, stderr) => {
		expect(
			unreached(failed(stderr)),
			`a push that failed saying «${stderr.trim()}» was never taken up`,
		).toBe(true);
	});

	it("reads no push that went as one, whatever it printed", () => {
		expect(
			unreached({ ...REFUSED, code: 0 }),
			"a push that exited 0 was taken up, whatever it printed",
		).toBe(false);
	});
});

describe("what an answer says of a push that went late", () => {
	it.each([
		[
			1,
			"at try 2: the remote's host turned the first away before anything was sent",
		],
		[
			3,
			"at try 4: the remote's host turned the first 3 away before anything was sent",
		],
	])("says the try it went at after %i turned away", (turnedAway, said) => {
		expect(reachedLate(turnedAway)).toBe(said);
	});
});
