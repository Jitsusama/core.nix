/**
 * What the program a home machine's act runs reads before it fetches
 * a commit for another machine, and what it says it handed over.
 * `snapshot-home.test.ts` runs the road whole, over git itself.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { Exec } from "../../../lib/core/exec/index.ts";
import {
	carryAsked,
	carryAtHome,
	handedFrom,
	handedWritten,
} from "../../../lib/core/work/snapshot-at-home.ts";

const ROW = ["--host", "github.com"];
const COMMIT = "0123456789abcdef0123456789abcdef01234567";
const PAGE = `https://github.com/harbour/quay/commit/${COMMIT}`;

describe("the words the program takes", () => {
	it("reads the row's hosts and repositories, then the commit's page", () => {
		expect(carryAsked([...ROW, "--repo", "Harbour/*", PAGE])).toEqual({
			ok: true,
			page: PAGE,
			host: "github.com",
			owner: "harbour",
			repo: "quay",
			commit: COMMIT,
		});
	});

	it.each([
		["no host at all", [PAGE]],
		["a branch's page", [...ROW, "https://github.com/harbour/quay/tree/main"]],
		["a commit named by part of its id", [...ROW, PAGE.slice(0, -28)]],
		["an owner that is a step up", [...ROW, PAGE.replace("harbour", "..")]],
		["a page with a query", [...ROW, `${PAGE}?diff=split`]],
	])("reads nothing for %s", (_what, words) => {
		expect(carryAsked(words)).toMatchObject({ ok: false });
	});

	it("refuses a host or a repository its row does not list", () => {
		expect(carryAsked(["--host", "hub.com", PAGE])).toEqual({
			ok: false,
			why: "github.com is not on this machine's list of hosts a commit is carried from for another machine",
		});
		expect(carryAsked([...ROW, "--repo", "wharf/*", PAGE])).toEqual({
			ok: false,
			why: "harbour/quay is not on this machine's list of repositories a commit is carried from for another machine",
		});
	});
});

describe("what the program says it handed over", () => {
	const handed = {
		file: `${COMMIT}.bundle`,
		bytes: 512,
		sha256: "ab".repeat(32),
		commit: COMMIT,
		repo: "harbour/quay",
	};

	it("is one object on the last line, read whole or not at all", () => {
		expect(handedFrom(handedWritten(handed))).toEqual(handed);
		expect(handedFrom(`a line git wrote\n${handedWritten(handed)}`)).toEqual(
			handed,
		);
		expect(handedFrom('{"file":"01')).toBeUndefined();
		expect(
			handedFrom(handedWritten({ ...handed, file: "../quay.bundle" })),
		).toBeUndefined();
		expect(
			handedFrom(handedWritten({ ...handed, sha256: "ab" })),
		).toBeUndefined();
	});
});

describe("fetching a commit for another machine", () => {
	/** The program on a machine whose git ends a fetch as `said`. */
	const run = (hands: string | undefined, said: { code: number }) => {
		const record: Record<string, unknown>[] = [];
		const asked: string[][] = [];
		const exec: Exec = async (_command, args) => {
			asked.push(args);
			return args.includes("fetch")
				? { ...said, stdout: "", stderr: "fatal: remote error: not our ref" }
				: { code: 0, stdout: "", stderr: "" };
		};
		const folder = mkdtempSync(join(tmpdir(), "carry-"));
		const ended = carryAtHome(
			{
				exec,
				record: (line) => record.push(line),
				folder,
				hands,
				now: () => new Date("2026-12-18T01:00:00Z"),
			},
			[...ROW, PAGE],
		).finally(() => rmSync(folder, { recursive: true, force: true }));
		return { ended, record, asked };
	};

	it("fetches nothing where its node gave the run no folder to leave a file in", async () => {
		const { ended, record, asked } = run(undefined, { code: 0 });

		expect(await ended).toEqual({
			code: 3,
			why: "this run was given no folder to leave a file in (MYCELIUM_ACT_HANDS), as an act whose row says it hands one is",
		});
		expect(asked).toEqual([]);
		expect(record).toMatchObject([{ act: "commit-carry", ended: 3 }]);
	});

	it("says the host's own words where it gave no such commit, and keeps a line", async () => {
		const { ended, record } = run("/nowhere/hands", { code: 128 });

		expect(await ended).toMatchObject({ code: 1 });
		expect(record).toEqual([
			{
				at: "2026-12-18T01:00:00.000Z",
				act: "commit-carry",
				page: PAGE,
				ended: 1,
				why: expect.stringContaining("not our ref"),
			},
		]);
	});
});
