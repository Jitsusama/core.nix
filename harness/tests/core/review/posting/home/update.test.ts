/**
 * A pull's branch brought up from its base: the one judge, run on the
 * machine that asks the host, and the ask of the person's own machine
 * where the host refuses this one.
 *
 * On 17 December a session on a machine the host refused could not
 * bring its own pull's branch up, and the person's steward ran the
 * host's CLI for it by hand.
 */

import { describe, expect, it } from "vitest";
import type { Exec } from "../../../../../lib/core/exec/index.ts";
import { HomeActRefused } from "../../../../../lib/core/review/posting/home/acted.ts";
import {
	updateAtHome,
	updatedFrom,
	updatedWritten,
	updatingHome,
} from "../../../../../lib/core/review/posting/home/update.ts";
import type { HomeRoad } from "../../../../../lib/core/web/at-home.ts";

const HOSTS = ["--host", "github.com"];
const PAGE = "https://github.com/harbour/quay/pull/7";
const HEAD = "0123456789abcdef0123456789abcdef01234567";

/** A host that says `pull` of the pull and answers the update `put`. */
function host(
	pull: Record<string, unknown> = {},
	put: { code: number; stdout?: string; stderr?: string } = { code: 0 },
) {
	const asked: string[][] = [];
	const record: Record<string, unknown>[] = [];
	const exec: Exec = async (_command, args) => {
		asked.push(args);
		if (args.includes("PUT")) return { stdout: "", stderr: "", ...put };
		const answer = args.includes("user")
			? { login: "Ada" }
			: { state: "open", head: { sha: HEAD }, user: { login: "ada" }, ...pull };
		return { code: 0, stdout: JSON.stringify(answer), stderr: "" };
	};
	const run = (words = [...HOSTS, PAGE]) =>
		updateAtHome(
			{
				exec,
				record: (line) => record.push(line),
				now: () => new Date("2026-12-17T22:41:00Z"),
			},
			words,
		);
	const puts = () => asked.filter((args) => args.includes("PUT"));
	return { run, puts, record };
}

describe("bringing a pull's branch up from its base", () => {
	it("asks the host for the person's own open pull, at the head it read, and keeps a line", async () => {
		const { run, puts, record } = host();

		const ended = await run();

		expect(ended).toMatchObject({ updated: { was: HEAD, upToDate: false } });
		expect(puts()).toEqual([
			[
				"api",
				"-X",
				"PUT",
				"repos/harbour/quay/pulls/7/update-branch",
				"-f",
				`expected_head_sha=${HEAD}`,
			],
		]);
		expect(record).toEqual([
			{
				at: "2026-12-17T22:41:00.000Z",
				act: "pull-update",
				page: PAGE,
				ended: 0,
				was: HEAD,
				upToDate: false,
			},
		]);
	});

	it("says the branch held its base already where the host has nothing new for it", async () => {
		const { run } = host(
			{},
			{
				code: 1,
				stderr: "gh: There are no new commits on the base branch. (HTTP 422)",
			},
		);

		expect(await run()).toMatchObject({
			updated: { was: HEAD, upToDate: true },
		});
	});

	it.each([
		[
			"the pull is closed",
			{ state: "closed" },
			4,
			`the host says ${PAGE} is not open`,
		],
		[
			"another wrote the pull",
			{ user: { login: "robin" } },
			5,
			`robin wrote ${PAGE}, and a pull's branch is brought up for another machine only on a pull the account signed in here wrote`,
		],
	])(
		"asks the host for nothing where %s, and keeps a line of the refusal",
		async (_what, pull, code, why) => {
			const { run, puts, record } = host(pull);

			expect(await run()).toEqual({ code, why });
			expect(puts()).toEqual([]);
			expect(record).toMatchObject([{ ended: code, why, page: PAGE }]);
		},
	);

	it("says the branch moved where the host holds another head than it was asked at", async () => {
		const { run, record } = host(
			{},
			{
				code: 1,
				stderr:
					"gh: expected head sha didn't match current head ref. (HTTP 422)",
			},
		);

		expect(await run()).toMatchObject({ code: 4 });
		expect(record).toMatchObject([{ ended: 4 }]);
	});

	it("says the host's own words where it did not bring the branch up", async () => {
		const { run } = host(
			{},
			{
				code: 1,
				stderr: "gh: merge conflict between base and head (HTTP 422)",
			},
		);

		expect(await run()).toEqual({
			code: 1,
			why: `the host did not bring the branch of ${PAGE} up: gh: merge conflict between base and head (HTTP 422)`,
		});
	});

	it("reads no host for a pull of a repository its row does not name", async () => {
		const { run, puts, record } = host();

		expect(
			await run(["--host", "github.com", "--repo", "harbour/pier", PAGE]),
		).toEqual({
			code: 3,
			why: "harbour/quay is not on this machine's list of repositories a pull's branch is brought up on for another machine",
		});
		expect(puts()).toEqual([]);
		expect(record).toMatchObject([{ ended: 3 }]);
	});

	it("reads no host for a page of a host its row does not list, or words in no shape", async () => {
		const { run, puts, record } = host();

		expect(await run(["--host", "hub.com", PAGE])).toEqual({
			code: 3,
			why: "github.com is not on this machine's list of hosts a pull's branch is brought up on for another machine",
		});
		expect(await run([PAGE])).toMatchObject({ code: 3 });
		expect(puts()).toEqual([]);
		expect(record).toMatchObject([{ ended: 3 }, { ended: 3 }]);
	});

	it("says the host's refusal of this machine, so its caller can ask the person's own", async () => {
		const refused =
			"gh: Although you appear to have the correct authorization credentials, the `harbour` organization has an IP allow list enabled, and your IP address is not permitted to access this resource. (HTTP 403)";
		const exec: Exec = async () => ({ code: 1, stdout: "", stderr: refused });

		const ended = await updateAtHome({ exec, record: () => undefined }, [
			...HOSTS,
			PAGE,
		]);

		expect(ended).toMatchObject({ code: 1 });
		expect("why" in ended ? ended.why : "").toContain("IP allow list enabled");
	});
});

describe("asking the person's own machine to bring a branch up", () => {
	it("sends the pull's page alone, and reads what that machine answered", async () => {
		const asked: unknown[] = [];
		const road: HomeRoad = {
			home: async () => "kestrel",
			acts: async (words, _signal, input) => {
				asked.push({ words, input });
				return {
					code: 0,
					stdout: updatedWritten({ was: HEAD, upToDate: false }),
					stderr: "",
				};
			},
		};

		expect(await updatingHome(road, PAGE)).toEqual({
			home: "kestrel",
			was: HEAD,
			upToDate: false,
		});
		expect(asked).toEqual([
			{
				words: ["act", "pull-update", "--on", "kestrel", "--", PAGE],
				input: undefined,
			},
		]);
	});

	it("says what that machine said where it brought nothing up", async () => {
		const road: HomeRoad = {
			home: async () => "kestrel",
			acts: async () => ({
				code: 5,
				stdout: "",
				stderr: "pi-pull-update-at-home: robin wrote it",
			}),
		};

		const said = await updatingHome(road, PAGE).catch(
			(error: unknown) => error,
		);

		expect(said).toBeInstanceOf(HomeActRefused);
		expect(String(said)).toContain(
			`the update of ${PAGE}'s branch from its base`,
		);
		expect(String(said)).toContain('"robin wrote it"');
	});

	it("reads an answer whole or not at all", () => {
		expect(updatedFrom(updatedWritten({ was: HEAD, upToDate: true }))).toEqual({
			was: HEAD,
			upToDate: true,
		});
		expect(updatedFrom('{"was":"01')).toBeUndefined();
		expect(updatedFrom('{"was":7,"upToDate":true}')).toBeUndefined();
		expect(updatedFrom("[]")).toBeUndefined();
	});
});
