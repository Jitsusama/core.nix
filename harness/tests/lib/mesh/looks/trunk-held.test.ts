/**
 * The newest point of a repository's trunk that a commit holds: asked
 * of GitHub once a commit, kept for good, and asked again of a
 * repository that didn't hold the commit only after an hour.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	ASK_AGAIN_MS,
	dueOfCommit,
	heldAskOf,
	heldFrom,
	keepOfCommit,
	keptOfCommit,
	trunkHeldBy,
	unansweredOf,
} from "../../../../lib/mesh/looks/trunk-held.ts";

const COMMIT = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const WIDGETS = { repository: "github.com/acme/widgets", trunk: "main" };
const GEARS = { repository: "github.com/acme/gears", trunk: "trunk" };

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "trunk-held-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

describe("asking a host where a commit holds a trunk", () => {
	it("asks GitHub to compare the trunk with the commit, cut to what is read", () => {
		expect(heldAskOf(WIDGETS, COMMIT)).toEqual([
			"api",
			"--hostname",
			"github.com",
			`repos/acme/widgets/compare/main...${COMMIT}`,
			"--jq",
			"{status: .status, made: .merge_base_commit.commit.committer.date}",
		]);
	});

	it("asks nothing of another host, or with a commit or a branch not shaped as one", () => {
		expect([
			heldAskOf(
				{ repository: "git.example/acme/widgets", trunk: "main" },
				COMMIT,
			),
			heldAskOf(WIDGETS, "d3049eb4"),
			heldAskOf({ ...WIDGETS, trunk: "main..x y" }, COMMIT),
		]).toEqual([undefined, undefined, undefined]);
	});

	it("reads when the point held was made, that the host knows no such commit, or nothing", () => {
		expect([
			heldFrom('{"made":"2026-12-16T02:14:00Z","status":"behind"}\n'),
			heldFrom('{"message":"Not Found","status":"404"}'),
			heldFrom('{"status":"behind","made":null}'),
			heldFrom('{"message":"API rate limit exceeded","status":"403"}'),
			heldFrom(""),
		]).toEqual([
			Date.parse("2026-12-16T02:14:00Z"),
			"not-held",
			undefined,
			undefined,
			undefined,
		]);
	});
});

describe("what is kept of a commit", () => {
	it("keeps a point held for good and a repository without the commit for an hour", () => {
		keepOfCommit(dir, COMMIT, WIDGETS.repository, NOON - 1, NOON);
		keepOfCommit(dir, COMMIT, GEARS.repository, "not-held", NOON);
		const kept = keptOfCommit(dir, COMMIT);

		expect([
			kept.held,
			dueOfCommit(kept, [WIDGETS, GEARS], NOON + ASK_AGAIN_MS - 1),
			dueOfCommit(kept, [WIDGETS, GEARS], NOON + ASK_AGAIN_MS),
		]).toEqual([
			[{ repository: WIDGETS.repository, made: NOON - 1 }],
			[],
			[GEARS],
		]);
	});

	it("asks of each repository on GitHub once, and of none elsewhere", () => {
		const elsewhere = {
			repository: "https://git.example/acme/widgets",
			trunk: "main",
		};

		expect(
			dueOfCommit({ held: [], not: [] }, [WIDGETS, WIDGETS, elsewhere], NOON),
		).toEqual([WIDGETS]);
	});

	it("reads a torn file, or none, as nothing known", () => {
		writeFileSync(join(dir, `${COMMIT}.json`), '{"v":1,"held":[{"repo');

		expect([
			keptOfCommit(dir, COMMIT),
			keptOfCommit(dir, COMMIT.replace("d", "e")),
		]).toEqual([
			{ held: [], not: [] },
			{ held: [], not: [] },
		]);
	});
});

describe("where a commit holds each trunk", () => {
	it("asks once, keeps what the host said and asks no more of what it holds", async () => {
		const asked: string[] = [];
		const gh = async (args: readonly string[]) => {
			asked.push(args[3] ?? "");
			return args[3]?.includes("/widgets/")
				? '{"made":"2026-12-08T11:00:00Z","status":"behind"}'
				: '{"message":"Not Found","status":"404"}';
		};
		const held = [{ repository: WIDGETS.repository, made: NOON - 3_600_000 }];

		expect([
			await trunkHeldBy(dir, COMMIT, [WIDGETS, GEARS], gh, NOON),
			await trunkHeldBy(dir, COMMIT, [WIDGETS, GEARS], gh, NOON + 1),
			asked.length,
		]).toEqual([held, held, 2]);
	});

	it("keeps nothing of a host that couldn't be asked, so it is asked again", async () => {
		let asks = 0;
		const down = async () => {
			asks += 1;
			throw new Error("no network");
		};
		const silent = async () => {
			asks += 1;
			return undefined;
		};

		expect([
			await trunkHeldBy(dir, COMMIT, [WIDGETS], down, NOON),
			await trunkHeldBy(dir, COMMIT, [WIDGETS], silent, NOON),
			asks,
		]).toEqual([[], [], 2]);
	});

	it("names as unanswered a repository its host said nothing of, and none it holds or doesn't", async () => {
		const gadgets = { repository: "github.com/acme/gadgets", trunk: "main" };
		keepOfCommit(dir, COMMIT, WIDGETS.repository, NOON - 1, NOON);
		keepOfCommit(dir, COMMIT, GEARS.repository, "not-held", NOON);

		expect(
			unansweredOf(dir, COMMIT, [WIDGETS, GEARS, gadgets, gadgets]),
		).toEqual([gadgets.repository]);
	});
});
