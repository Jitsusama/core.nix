/**
 * The program a home machine's act runs for a review another machine
 * sent: the words it takes, what it reads of the pull with this
 * machine's sign-in, the gates every body passes, and the one review
 * it posts and writes down, so the next ask finds a pull has its
 * review. Anything of the account can start it without the node, so
 * it holds its page to its own list again.
 */

import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { Exec } from "../../../../../lib/core/exec/index.ts";
import type { WireReview } from "../../../../../lib/core/review/index.ts";
import {
	asked,
	gated,
	type HomeDeps,
	keptIn,
	postAtHome,
} from "../../../../../lib/core/review/posting/home/at-home.ts";
import {
	draftWritten,
	ENDS,
	type HomeDraft,
	postedFrom,
} from "../../../../../lib/core/review/posting/home/wire.ts";
import type { ListedAuthor } from "../../../../../lib/core/review/posting/posting.ts";
import { claimGitHubReference } from "../../../../../lib/core/review/providers/github/claims.ts";
import { createGitHubProvider } from "../../../../../lib/core/review/providers/github/index.ts";

const PAGE = "https://github.com/harbour/quay/pull/7";
const HEAD = "0123456789abcdef0123456789abcdef01234567";
const HOSTS = ["--host", "github.com"];

const DIFF = `diff --git a/lib/app.ts b/lib/app.ts
index 1f0c2aa..9b7d3e1 100644
--- a/lib/app.ts
+++ b/lib/app.ts
@@ -1,3 +1,4 @@
 const first = "one";
-const second = 2;
+const second = "two";
+const third = "three";
 const last = "four";
`;

const DRAFT: HomeDraft = {
	head: HEAD,
	verdict: "approve",
	body: "Reads well.",
	remarks: [
		{
			path: "lib/app.ts",
			line: 2,
			side: "new",
			body: "A number reads better.",
		},
		{ path: "lib/app.ts", line: 90, side: "new", body: "And down here too." },
	],
};

describe("the words the program takes", () => {
	it("reads the row's hosts, then the pull's page", () => {
		expect(asked([...HOSTS, "--host", "Code.Example", PAGE])).toEqual({
			ok: true,
			page: PAGE,
			host: "github.com",
			owner: "harbour",
			repo: "quay",
			number: "7",
		});
	});

	it.each([
		["no host at all", [PAGE]],
		["a word that is no row's", ["--most", "9", ...HOSTS, PAGE]],
		["a host with no name", ["--host", PAGE]],
		["no page", HOSTS],
		["a page over plain http", [...HOSTS, PAGE.replace("https", "http")]],
		["a page with a port", [...HOSTS, PAGE.replace(".com", ".com:8443")]],
		["a page with a user", [...HOSTS, PAGE.replace("//", "//ada@")]],
		["a page that is no pull's", [...HOSTS, "https://github.com/harbour/quay"]],
		["a page with more after its number", [...HOSTS, `${PAGE}/files`]],
		["a page with a query", [...HOSTS, `${PAGE}?a=1`]],
		["a pull numbered nothing", [...HOSTS, PAGE.replace("/7", "/0")]],
		["a host in capitals", [...HOSTS, PAGE.replace("github", "GitHub")]],
	])("reads nothing for %s", (_what, words) => {
		expect(asked(words)).toMatchObject({ ok: false });
	});

	it("holds a row that names repositories to them, and lets any through where it names none", () => {
		expect(asked(["--repo", "Harbour/*", ...HOSTS, PAGE])).toMatchObject({
			ok: true,
			repo: "quay",
		});
		expect(asked([...HOSTS, "--repo", "harbour/quay", PAGE])).toMatchObject({
			ok: true,
		});
		expect(asked([...HOSTS, "--repo", "harbour/pier", PAGE])).toEqual({
			ok: false,
			why: "harbour/quay is not on this machine's list of repositories a review is posted on for another machine",
		});
		expect(asked([...HOSTS, "--repo", "harbour", PAGE])).toMatchObject({
			ok: false,
		});
	});

	it("refuses a host its row does not list, by its whole name", () => {
		expect(asked(["--host", "hub.com", PAGE])).toEqual({
			ok: false,
			why: "github.com is not on this machine's list of hosts a review is posted on for another machine",
		});
	});
});

describe("the gates a body passes before it is posted in the person's name", () => {
	const none = () => undefined;

	it("lets through a review that reads as the person's own", () => {
		expect(gated(DRAFT, none)).toBeUndefined();
	});

	it("refuses one whose summary or remark opens with the command that queues a merge", () => {
		expect(gated({ ...DRAFT, body: "/merge" }, none)).toContain(
			"the command that queues a merge",
		);
		expect(
			gated(
				{
					...DRAFT,
					remarks: [
						{ path: "lib/app.ts", line: 2, side: "new", body: " /MERGE now" },
					],
				},
				none,
			),
		).toContain("the command that queues a merge");
	});

	it("refuses one that bears a mark of our workings, in the words that name it", () => {
		const seen: string[][] = [];
		const marks = (bodies: readonly string[]) => {
			seen.push([...bodies]);
			return "it carries a cell's address";
		};

		expect(gated(DRAFT, marks)).toBe("it carries a cell's address");
		expect(seen).toEqual([
			["Reads well.", "A number reads better.", "And down here too."],
		]);
	});

	it("refuses one that breaks the prose standard, naming the rule", () => {
		expect(gated({ ...DRAFT, body: "Fine \u2014 mostly." }, none)).toContain(
			"never use emdashes",
		);
	});
});

describe("the record of what this road posted", () => {
	it("is none where nothing was written yet", () => {
		expect(keptIn(join(tmpdir(), "no-such-record.jsonl"))).toEqual([]);
	});

	it("keeps each whole line, past one cut short and one in no shape", () => {
		const file = join(mkdtempSync(join(tmpdir(), "kept-")), "posted.jsonl");
		writeFileSync(
			file,
			[
				JSON.stringify({ pull: PAGE, head: HEAD, verdict: "approve", at: "x" }),
				JSON.stringify({ pull: PAGE, head: HEAD, verdict: "merge" }),
				'{"pull":"https://gi',
				"",
			].join("\n"),
		);

		expect(keptIn(file)).toEqual([
			{ pull: PAGE, head: HEAD, verdict: "approve" },
		]);
	});
});

/** The machine a run stands on: its host, its list, and what it posted. */
function machine(
	more: {
		pull?: Record<string, unknown>;
		listed?: ListedAuthor[];
		node?: HomeDeps["node"];
		refuses?: string;
	} = {},
) {
	const posted: WireReview[] = [];
	const exec: Exec = async (_command, args) => {
		const answer = args.includes("user")
			? { login: "ada" }
			: {
					state: "open",
					head: { sha: HEAD },
					user: { login: "robin", id: 41 },
					requested_reviewers: [{ login: "Ada" }],
					...more.pull,
				};
		return { code: 0, stdout: JSON.stringify(answer), stderr: "" };
	};
	const record = join(mkdtempSync(join(tmpdir(), "home-")), "posted.jsonl");
	const deps: HomeDeps = {
		exec,
		provider: {
			...createGitHubProvider({ exec }),
			changes: {
				...createGitHubProvider({ exec }).changes,
				diff: async () => DIFF,
			} as HomeDeps["provider"]["changes"],
			conversation: {
				...createGitHubProvider({ exec }).conversation,
				postReview: async (_change: unknown, review: WireReview) => {
					if (more.refuses) throw new Error(more.refuses);
					posted.push(review);
					return { url: `${PAGE}#pullrequestreview-1` };
				},
			} as HomeDeps["provider"]["conversation"],
		},
		change: (page) => claimGitHubReference(page),
		config: async () => ({
			listed: more.listed ?? [{ author: "robin" }],
			own: [],
		}),
		node: more.node ?? (async () => undefined),
		workings: () => undefined,
		record,
		now: () => Date.parse("2026-12-17T10:00:00Z"),
	};
	const run = (draft: HomeDraft = DRAFT, words = [...HOSTS, PAGE]) =>
		postAtHome(deps, words, draftWritten(draft));
	return { run, posted, record, deps };
}

describe("posting a review another machine sent", () => {
	it("posts it as one review, a remark off the diff in its summary, and says what let it go", async () => {
		const { run, posted } = machine();

		const ended = await run();

		expect(ended.code).toBe(0);
		expect(postedFrom("out" in ended ? ended.out : "")).toEqual({
			url: `${PAGE}#pullrequestreview-1`,
			author: "robin",
			on: { by: "list" },
			inBody: 1,
		});
		expect(posted).toHaveLength(1);
		expect(posted[0]?.verdict).toBe("approve");
		expect(posted[0]?.comments.map((one) => one.body)).toEqual([
			"A number reads better.",
		]);
		expect(posted[0]?.body).toContain("Reads well.");
		expect(posted[0]?.body).toContain("And down here too.");
	});

	it("writes down what it posted, so a second ask of that head posts nothing", async () => {
		const { run, posted, record } = machine();

		await run();
		const again = await run();

		expect(JSON.parse(readFileSync(record, "utf8").trim())).toEqual({
			at: "2026-12-17T10:00:00.000Z",
			pull: PAGE,
			head: HEAD,
			verdict: "approve",
			bytes: Buffer.byteLength(draftWritten(DRAFT)),
			on: { by: "list" },
		});
		expect(again).toMatchObject({ code: ENDS.again });
		expect(posted).toHaveLength(1);
	});

	it("posts nothing where its record can't be written, since one review a head is read from it", async () => {
		const { deps, posted, record } = machine();
		writeFileSync(record, "");

		const ended = await postAtHome(
			{ ...deps, record: join(record, "under-a-file.jsonl") },
			[...HOSTS, PAGE],
			draftWritten(DRAFT),
		);

		expect(ended).toMatchObject({ code: 1 });
		expect("why" in ended ? ended.why : "").toContain(
			"this machine's record of what it posts could not be written, so nothing was posted",
		);
		expect(posted).toEqual([]);
	});

	it("takes its line back where the host took no review, so that head can be asked again", async () => {
		const { run, record } = machine({ refuses: "gh: Validation Failed" });

		await run();

		const lines = readFileSync(record, "utf8").trim().split("\n");
		expect(lines.map((line) => JSON.parse(line))).toMatchObject([
			{ pull: PAGE, head: HEAD, verdict: "approve", on: { by: "list" } },
			{ pull: PAGE, head: HEAD, undone: true },
		]);
		expect(keptIn(record)).toEqual([]);
	});

	it("reads the person as asked from the host, whatever case it names them in", async () => {
		const listed = [{ author: "robin", whenAsked: true as const }];

		expect(await machine({ listed }).run()).toMatchObject({ code: 0 });
		expect(
			await machine({ listed, pull: { requested_reviewers: [] } }).run(),
		).toMatchObject({ code: ENDS.held });
	});

	it("tells the node whose pull it is, by the number the host gives the account", async () => {
		const asked: unknown[] = [];
		const { run } = machine({
			node: async (of) => {
				asked.push({ ...of, pull: of.pull.account });
				return { says: "hold", why: "the person asked to be shown it first" };
			},
		});

		expect(await run()).toEqual({
			code: ENDS.held,
			why: "the person asked to be shown it first",
		});
		expect(asked).toEqual([
			{
				page: PAGE,
				host: "github.com",
				repository: "harbour/quay",
				pull: "41",
			},
		]);
	});

	it.each([
		["a pull that is closed", { state: "closed" }, ENDS.moved],
		[
			"a pull that moved on",
			{ head: { sha: HEAD.replace("0", "f") } },
			ENDS.moved,
		],
		["an author on no list", { user: { login: "sasha" } }, ENDS.held],
		["a pull the host says too little of", { head: {} }, ENDS.failed],
	])("posts nothing on %s", async (_what, pull, code) => {
		const { run, posted } = machine({ pull });

		expect(await run()).toMatchObject({ code });
		expect(posted).toEqual([]);
	});

	it("posts nothing where a body is one no post in the person's name carries", async () => {
		const { run, posted } = machine();

		expect(await run({ ...DRAFT, body: "/merge" })).toMatchObject({
			code: ENDS.gate,
		});
		expect(posted).toEqual([]);
	});

	it("posts nothing for words or a draft in no shape, and reads no host for them", async () => {
		const { deps, posted } = machine();

		expect(await postAtHome(deps, [PAGE], draftWritten(DRAFT))).toMatchObject({
			code: ENDS.shape,
		});
		expect(
			await postAtHome(deps, [...HOSTS, PAGE], '{"head":"main"}'),
		).toMatchObject({ code: ENDS.shape });
		expect(posted).toEqual([]);
	});

	it("says the host's own words where it took no review, and writes nothing down", async () => {
		const { run, record } = machine({
			refuses: "gh: Validation Failed (HTTP 422)",
		});

		expect(await run()).toEqual({
			code: ENDS.failed,
			why: "gh: Validation Failed (HTTP 422)",
		});
		expect(keptIn(record)).toEqual([]);
	});
});
