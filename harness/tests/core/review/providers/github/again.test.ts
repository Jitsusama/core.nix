/**
 * A write GitHub's host failed on is asked again by the provider, and
 * refused only once that is spent.
 *
 * On 17 December the host died on one pull request's move to ready
 * five times in two minutes, and broke on another session's create
 * five times, and each time the session was handed the host's words
 * with nothing of what to do next, so it asked again at once. These
 * hold what the provider does of itself: it leaves a wait, reads back
 * whether the write took all the same, asks again, and past three
 * askings says how long to leave it. A no of the host's is no failure
 * and is asked once.
 */

import { describe, expect, it } from "vitest";
import type { Exec, ExecResult } from "../../../../../lib/core/exec/index.ts";
import type {
	ChangeRef,
	RepoLocator,
} from "../../../../../lib/core/review/index.ts";
import { githubAuthoring } from "../../../../../lib/core/review/index.ts";
import {
	HOST_AGAIN_MS,
	HOST_ASKED_AT_MOST,
} from "../../../../../lib/core/review/providers/github/again.ts";

const repo: RepoLocator = { key: "github:o/r" };

/** The pull request every case here moves or makes. */
const ref: ChangeRef = { provider: "github", repo, id: "7", label: "o/r#7" };

/** What the REST API answers with for a pull request. */
const pull = JSON.stringify({
	number: 7,
	title: "Do the thing",
	state: "open",
	draft: false,
	base: { ref: "main" },
	head: { ref: "topic", sha: "abc123" },
});

const topic = {
	repo,
	base: "main",
	head: "topic",
	title: "Do the thing",
	body: "because",
	draft: false,
};

/** A call the host answered. */
function answered(stdout: string): ExecResult {
	return { code: 0, stdout, stderr: "" };
}

/** A call that failed with these words of gh's, and this body of the host's. */
function failed(stderr: string, stdout = ""): ExecResult {
	return { code: 1, stdout, stderr };
}

/** GitHub's GraphQL dying on a query, as gh said it on 17 December. */
const DIED = failed(
	"gh: Something went wrong while executing your query. This may be the result of a timeout, or it could be a GitHub bug. Please include `0000:000000:0000000:0000000:00000000` when reporting this issue.",
);

/** A create the host answered 500 to with no body, as gh says it. */
const UNREAD = failed("unexpected end of JSON input");

/** A status of the host's own breaking. */
const BROKE = failed("gh: Bad Gateway (HTTP 502)");

/** What the host answers each kind of call with, in turn. */
interface Script {
	/** Each move between draft and ready, a GraphQL mutation. */
	readonly moves?: ExecResult[];
	/** Each read of whether the pull request is a draft. */
	readonly drafts?: ExecResult[];
	/** Each create of a pull request. */
	readonly creates?: ExecResult[];
	/** Each listing of the open pull requests from a head. */
	readonly opens?: ExecResult[];
}

/**
 * A host that answers by `script`, with the waits the provider left
 * and how often it asked for each kind. A kind asked past its script
 * fails as nothing the host says, so an asking too many shows.
 */
function hostOf(script: Script) {
	const asked = { moves: 0, drafts: 0, creates: 0, opens: 0 };
	const waits: number[] = [];
	const next = (kind: keyof Script): ExecResult => {
		asked[kind] += 1;
		return (
			script[kind]?.[asked[kind] - 1] ??
			failed(`the script holds no answer ${asked[kind]} for ${kind}`)
		);
	};
	const exec: Exec = async (_command, args) => {
		const joined = args.join(" ");
		if (joined.includes(".node_id")) return answered("PR_abc\n");
		if (args.includes("graphql")) return next("moves");
		if (joined.includes(".draft")) return next("drafts");
		if (args.includes("POST")) return next("creates");
		if (joined.includes("state=open")) return next("opens");
		return failed(`the host is asked nothing like: ${joined}`);
	};
	const authoring = githubAuthoring(exec, async (ms) => {
		waits.push(ms);
	});
	return { authoring, asked, waits };
}

/** The words a call was refused with, or none where it wasn't. */
async function refusal(call: Promise<unknown>): Promise<string | undefined> {
	return call.then(
		() => undefined,
		(error: Error) => error.message,
	);
}

describe("a move to ready the host failed on", () => {
	it("is asked again after a wait, where the pull request reads as still a draft", async () => {
		const { authoring, asked, waits } = hostOf({
			moves: [DIED, answered("{}")],
			drafts: [answered("true\n")],
		});

		await authoring.setDraft?.(ref, false);

		expect(asked.moves).toBe(2);
		expect(waits).toEqual([HOST_AGAIN_MS]);
	});

	it("is done where the pull request reads as ready all the same, with nothing asked again", async () => {
		const { authoring, asked } = hostOf({
			moves: [DIED],
			drafts: [answered("false\n")],
		});

		await authoring.setDraft?.(ref, false);

		expect(asked.moves).toBe(1);
	});

	it("is asked three times at most, and then says how often and how long to leave it", async () => {
		const { authoring, asked, waits } = hostOf({
			moves: [DIED, DIED, DIED],
			drafts: [answered("true\n"), answered("true\n"), answered("true\n")],
		});

		const said = await refusal(
			authoring.setDraft?.(ref, false) as Promise<void>,
		);

		expect(asked.moves).toBe(HOST_ASKED_AT_MOST);
		expect(waits).toEqual([HOST_AGAIN_MS, HOST_AGAIN_MS]);
		expect(said).toContain("readying pull request 7 failed");
		expect(said).toContain("Something went wrong while executing your query");
		expect(said).toMatch(/host failing, not its answer to what was asked/);
		expect(said).toMatch(
			/asked 3 times over 20 s here and the host failed each time; read back, it was not done/,
		);
		expect(said).toMatch(/leave five minutes before asking again\.$/);
	});

	it("says the pull request couldn't be read back where the host failed that too", async () => {
		const { authoring, asked } = hostOf({
			moves: [DIED, DIED, DIED],
			drafts: [BROKE, BROKE, BROKE],
		});

		const said = await refusal(
			authoring.setDraft?.(ref, false) as Promise<void>,
		);

		expect(asked.moves).toBe(HOST_ASKED_AT_MOST);
		expect(said).toMatch(/whether it took all the same couldn't be read back/);
		expect(said).not.toMatch(/it was not done/);
	});

	it("is asked once where the host said no, which is thrown as it came", async () => {
		const { authoring, asked, waits } = hostOf({
			moves: [
				failed(
					"gh: Could not resolve to a node with the global id of 'PR_abc'",
				),
			],
		});

		const said = await refusal(
			authoring.setDraft?.(ref, false) as Promise<void>,
		);

		expect(said).toBe(
			"readying pull request 7 failed: gh: Could not resolve to a node with the global id of 'PR_abc'",
		);
		expect(asked).toMatchObject({ moves: 1, drafts: 0 });
		expect(waits).toEqual([]);
	});
});

describe("a return to draft the host failed on", () => {
	it("is asked again where the pull request reads as still ready", async () => {
		const { authoring, asked } = hostOf({
			moves: [BROKE, answered("{}")],
			drafts: [answered("false\n")],
		});

		await authoring.setDraft?.(ref, true);

		expect(asked.moves).toBe(2);
	});
});

describe("a create the host failed on", () => {
	it("is asked again after a wait, where no pull request from the head is open", async () => {
		const { authoring, asked, waits } = hostOf({
			creates: [UNREAD, answered(pull)],
			opens: [answered("[]")],
		});

		const made = await authoring.propose(topic);

		expect(made.ref.id).toBe("7");
		expect(asked.creates).toBe(2);
		expect(waits).toEqual([HOST_AGAIN_MS]);
	});

	it("takes the pull request the host made all the same, creating no second", async () => {
		const { authoring, asked } = hostOf({
			creates: [UNREAD],
			opens: [answered(`[${pull}]`)],
		});

		const made = await authoring.propose(topic);

		expect(made.ref.id).toBe("7");
		expect(asked.creates).toBe(1);
	});

	it("is asked three times at most, and then says how often and how long to leave it", async () => {
		const { authoring, asked } = hostOf({
			creates: [UNREAD, BROKE, UNREAD],
			opens: [answered("[]"), answered("[]"), answered("[]")],
		});

		const said = await refusal(authoring.propose(topic));

		expect(asked.creates).toBe(HOST_ASKED_AT_MOST);
		expect(said).toContain("proposing topic onto main failed");
		expect(said).toMatch(/asked 3 times over 20 s here/);
		expect(said).toMatch(/leave five minutes before asking again\.$/);
	});

	it("is asked once where the host said no, which is thrown as it came", async () => {
		const { authoring, asked, waits } = hostOf({
			creates: [
				failed(
					"gh: Validation Failed (HTTP 422)",
					'{"message":"Validation Failed","errors":[{"message":"A pull request already exists for o:topic."}]}',
				),
			],
		});

		const said = await refusal(authoring.propose(topic));

		expect(said).toMatch(/A pull request already exists for o:topic/);
		expect(said).not.toMatch(/five minutes/);
		expect(asked).toMatchObject({ creates: 1, opens: 0 });
		expect(waits).toEqual([]);
	});
});
