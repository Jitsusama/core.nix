import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { filesOf, printed, sendersIn } from "../../scripts/void-owner.ts";

let scratch: string | null = null;

afterEach(() => {
	vi.unstubAllEnvs();
	if (scratch) rmSync(scratch, { recursive: true, force: true });
	scratch = null;
});

function message(
	folder: string,
	name: string,
	from: string,
	text: string,
): void {
	mkdirSync(folder, { recursive: true });
	writeFileSync(join(folder, name), JSON.stringify({ from, text }));
}

describe("the mesh senders a pull request is looked up in", () => {
	it("reads recent messages and the last two days' folders, and no older", () => {
		scratch = mkdtempSync(join(tmpdir(), "void-owner-"));
		const now = Date.parse("2026-11-14T16:00:00Z");
		message(scratch, "1-a.json", "2AF2DH", "opened quay/wharf#2430582");
		message(
			join(scratch, "2026-11-14"),
			"2-b.json",
			"2AF2DH",
			"pushed /pull/2430582",
		);
		message(
			join(scratch, "2026-11-13"),
			"3-c.json",
			"5FWIUS",
			"saw quay/wharf#2430582",
		);
		message(
			join(scratch, "2026-11-12"),
			"4-d.json",
			"OLD000",
			"quay/wharf#2430582",
		);
		message(scratch, "5-e.json", "ZZZZZZ", "something else");
		writeFileSync(join(scratch, "6-f.json"), "{ half written");

		const senders = sendersIn(
			scratch,
			["quay/wharf#2430582", "/pull/2430582"],
			now,
		);

		expect([...senders].sort()).toEqual(["2AF2DH", "2AF2DH", "5FWIUS"]);
	});
});

describe("what the void reads back", () => {
	it("gives a place a line, then what was tried", () => {
		const text = printed({
			candidates: [
				{
					address: "EO6QV7",
					title: "SITE",
					how: "its README names the site once",
				},
			],
			tried: ["the page cistern-part-two.quick.harbour.test", "his words"],
		});

		expect(text).toBe(
			"EO6QV7\tSITE\tits README names the site once\n" +
				"tried: the page cistern-part-two.quick.harbour.test; his words\n",
		);
	});
});

describe("the files a pull request touches", () => {
	const listing = JSON.stringify([
		{ filename: "areas/incubating/cistern/a.rs" },
		{ filename: "areas/incubating/cistern/b.rs" },
	]);
	// Every case says what the machine is told, so none reads the
	// config of the machine the tests run on.
	const untold = () => undefined;

	it("asks the change host the machine is told for a pull request's files there", () => {
		const asked: string[][] = [];
		const files = filesOf(
			{
				host: "changes.tideline.example",
				repo: "quay/wharf",
				number: "2431000",
			},
			(command, args) => {
				asked.push([command, ...args]);
				return listing;
			},
			() => "changes.tideline.example",
		);

		expect(files).toEqual([
			"areas/incubating/cistern/a.rs",
			"areas/incubating/cistern/b.rs",
		]);
		expect(asked).toEqual([
			[
				"dt",
				"api",
				"--host",
				"https://changes.tideline.example",
				"-R",
				"quay/wharf",
				"/api/v3/repos/quay/wharf/pulls/2431000/files?per_page=100",
			],
		]);
	});

	// The join the cases above step round by saying their host: told
	// nothing, the script asks the host the home folder's own config
	// names.
	it("asks the host the home folder's own config names, told no other", () => {
		scratch = mkdtempSync(join(tmpdir(), "void-owner-"));
		const config = join(scratch, ".config", "pi", "agentic-harness.pi");
		mkdirSync(config, { recursive: true });
		writeFileSync(
			join(config, "config.json"),
			JSON.stringify({
				sections: { workplace: { changeHost: "changes.shoal.example" } },
			}),
		);
		vi.stubEnv("HOME", scratch);
		const asked: string[][] = [];
		filesOf(
			{ host: "changes.shoal.example", repo: "quay/wharf", number: "7" },
			(command, args) => {
				asked.push([command, ...args]);
				return listing;
			},
		);
		expect(asked.map((ask) => ask.slice(0, 4))).toEqual([
			["dt", "api", "--host", "https://changes.shoal.example"],
		]);
	});

	it("asks GitHub for a GitHub pull request's files", () => {
		const asked: string[][] = [];
		filesOf(
			{ host: "github.com", repo: "a/b", number: "7" },
			(command, args) => {
				asked.push([command, ...args]);
				return listing;
			},
			untold,
		);

		expect(asked).toEqual([
			["gh", "api", "repos/a/b/pulls/7/files?per_page=100"],
		]);
	});

	// The package holds no host's name, so a machine told none asks
	// nobody of a pull request anywhere but GitHub.
	it("knows nothing of a change host's pull request on a machine told another, or none", () => {
		const pull = {
			host: "changes.tideline.example",
			repo: "quay/wharf",
			number: "2431000",
		};
		const asked: string[] = [];
		const run = (command: string) => {
			asked.push(command);
			return listing;
		};

		expect(filesOf(pull, run, () => "changes.shoal.example")).toBeUndefined();
		expect(filesOf(pull, run, () => undefined)).toBeUndefined();
		// A line with no host isn't the told host's, nor an untold one's.
		const hostless = { repo: pull.repo, number: pull.number };
		expect(filesOf(hostless, run, () => undefined)).toBeUndefined();
		expect(
			filesOf(hostless, run, () => "changes.tideline.example"),
		).toBeUndefined();
		expect(asked).toEqual([]);
	});

	it("knows nothing of a host it can't ask, or when asking fails", () => {
		const failing = (): string => {
			throw new Error("not signed in");
		};

		const github = { host: "github.com", repo: "a/b", number: "7" };
		expect(
			filesOf({ ...github, host: "example.com" }, () => listing, untold),
		).toBeUndefined();
		expect(filesOf(github, failing, untold)).toBeUndefined();
		expect(filesOf(github, () => "{}", untold)).toBeUndefined();
	});
});
