/**
 * A snapshot of a repository whose host refuses this machine by its
 * address: the machine that made this one fetches the one commit and
 * hands it over as a bundle, which is laid here in a store of the
 * work tool's own.
 *
 * Git runs for real against a stand-in for the host. The node, which
 * sends what the act's program left to whoever asked and lands it
 * only where the asker said it awaits it, is stood in.
 */

import { execFile } from "node:child_process";
import {
	mkdirSync,
	readdirSync,
	readFileSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { mkdtemp, rm, symlink } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../lib/core/exec/index.ts";
import type { HomeRoad, Ran } from "../../../lib/core/web/at-home.ts";
import { createGitTreeProvider } from "../../../lib/core/work/providers/git.ts";
import {
	carryAtHome,
	handedFrom,
} from "../../../lib/core/work/snapshot-at-home.ts";
import {
	type FromHome,
	snapshotFromHome,
} from "../../../lib/core/work/snapshot-home.ts";
import { withoutGitSettings } from "../../support/git-fixture.ts";

const REMOTE = "https://github.com/harbour/quay.git";
const ROW = ["--host", "github.com"];

/** Git with none of the machine's settings. */
const ENV = {
	...withoutGitSettings(process.env),
	GIT_CONFIG_GLOBAL: "/dev/null",
	GIT_CONFIG_SYSTEM: "/dev/null",
};

/** Who writes the stand-in host's commits. */
const AS_ADA = ["-c", "user.name=Ada", "-c", "user.email=ada@example.test"];

/** A command run for real, answered as an exec answers. */
const real: Exec = (command, args) =>
	new Promise((answer) => {
		execFile(command, args, { env: ENV }, (error, stdout, stderr) => {
			answer({
				code: error === null ? 0 : Number(error.code) || 1,
				stdout,
				stderr,
			});
		});
	});

/** Whether anything lies at `path`. */
const lies = (path: string) =>
	statSync(path, { throwIfNoEntry: false }) !== undefined;

let root: string;
let host: string;
let scratch: string;
let stores: string;
let first: string;
let second: string;

/** Git run in `folder`, its answer trimmed; a failure fails the case. */
async function git(folder: string, ...args: string[]): Promise<string> {
	const ran = await real("git", ["-C", folder, ...args]);
	if (ran.code !== 0) throw new Error(`git ${args.join(" ")}: ${ran.stderr}`);
	return ran.stdout.trim();
}

beforeEach(async () => {
	root = await mkdtemp(join(tmpdir(), "snapshot-home-"));
	host = join(root, "host.git");
	scratch = join(root, "scratch");
	stores = join(root, "stores");
	mkdirSync(scratch);
	const made = join(root, "made");
	await real("git", ["init", "-q", "-b", "main", made]);
	const commit = async (text: string) => {
		writeFileSync(join(made, "fix.txt"), text);
		await git(made, "add", "fix.txt");
		await git(made, ...AS_ADA, "commit", "-q", "-m", `say ${text.trim()}`);
		return git(made, "rev-parse", "HEAD");
	};
	first = await commit("one\n");
	second = await commit("two\n");
	await real("git", ["clone", "-q", "--bare", made, host]);
	// As the host this stands for answers a commit asked for by its name.
	await git(host, "config", "uploadpack.allowAnySHA1InWant", "true");
});

afterEach(() => rm(root, { recursive: true, force: true }));

/** What the node does with the file the act's program left. */
type Lands = "whole" | "never" | "spoiled";

/** The road, whose other end is the program run here and the node's send. */
function road(more: { row?: string[]; lands?: Lands } = {}) {
	const record: Record<string, unknown>[] = [];
	const asked: (readonly string[])[] = [];
	let waits = 0;
	const made: HomeRoad = {
		home: async () => "kestrel",
		pause: async () => {
			waits += 1;
		},
		acts: async (words): Promise<Ran> => {
			asked.push(words);
			const hands = join(root, `hands-${asked.length}`);
			const folder = join(root, `act-${asked.length}`);
			mkdirSync(hands);
			mkdirSync(folder);
			const ended = await carryAtHome(
				{
					exec: real,
					record: (line) => record.push(line),
					folder,
					hands,
					address: () => host,
					settings: [],
				},
				[...(more.row ?? ROW), words.at(-1) ?? ""],
			);
			if (!("out" in ended)) {
				const stderr = `pi-commit-carry-at-home: ${ended.why}`;
				return { code: ended.code, stdout: "", stderr };
			}
			const file = handedFrom(ended.out)?.file ?? "";
			const awaits = lies(join(scratch, "awaited", "kestrel", file));
			if (awaits && more.lands !== "never") {
				const bytes = readFileSync(join(hands, file));
				if (more.lands === "spoiled") {
					bytes[bytes.length - 1] = (bytes.at(-1) ?? 0) ^ 1;
				}
				mkdirSync(join(scratch, "bulk", "kestrel"), { recursive: true });
				writeFileSync(
					join(scratch, "bulk", "kestrel", `${file}.handed`),
					bytes,
				);
			}
			return { code: 0, stdout: ended.out, stderr: "" };
		},
	};
	return { made, record, asked, waited: () => waits };
}

/** The ask a snapshot makes, on this machine's own ground. */
const asking = (made: HomeRoad, over: Partial<FromHome> = {}) =>
	snapshotFromHome({
		exec: real,
		road: made,
		strict: false,
		scratch,
		stores,
		...over,
	});

/** Why nothing was laid, or nothing where it was. */
const why = (went: Awaited<ReturnType<ReturnType<typeof asking>>>) =>
	went.kind === "refused" ? went.reason : "";

/** The files the road leaves in the scratch once it is over. */
const left = () =>
	["awaited", "bulk"]
		.map((folder) => join(scratch, folder, "kestrel"))
		.flatMap((folder) => (lies(folder) ? readdirSync(folder) : []));

describe("a snapshot's commit fetched by the machine that made this one", () => {
	it("is laid in a store of its own, asked by the commit's page, and leaves nothing in the scratch", async () => {
		const { made, record, asked } = road();

		const went = await asking(made)(REMOTE, second);

		const store = join(stores, "github.com", "harbour", "quay.git");
		expect(went).toEqual({ kind: "laid", store, home: "kestrel" });
		expect(await git(store, "cat-file", "-t", second)).toBe("commit");
		expect(await git(store, "show", `${second}:fix.txt`)).toBe("two");
		expect(await git(store, "config", "remote.origin.url")).toBe(REMOTE);
		expect(asked).toEqual([
			[
				"act",
				"commit-carry",
				"--on",
				"kestrel",
				"--",
				`https://github.com/harbour/quay/commit/${second}`,
			],
		]);
		expect(left()).toEqual([]);
		expect(record).toMatchObject([
			{ act: "commit-carry", ended: 0, commit: second, repo: "harbour/quay" },
		]);
	});

	it("gives a store a snapshot is cut from as from a checkout, each commit beside the other", async () => {
		const { made } = road();
		const cuts = createGitTreeProvider({
			exec: real,
			stateDir: join(root, "trees"),
		});
		const cut = async (commit: string) => {
			const went = await asking(made)(REMOTE, commit);
			const store = went.kind === "laid" ? went.store : "";
			const held = await cuts.ensure({
				intent: "snapshot",
				repo: { key: "github:harbour/quay", localPath: store },
				purpose: "read-it",
				commit,
			});
			return readFileSync(join(held.path, "fix.txt"), "utf8");
		};

		expect(await cut(second)).toBe("two\n");
		expect(await cut(first)).toBe("one\n");
	});

	it.each([["awaited"], ["bulk"], [join("bulk", "kestrel")]])(
		"asks nothing where %s in the scratch is a link to another place",
		async (folder) => {
			const { made, asked } = road();
			const elsewhere = join(root, "elsewhere");
			mkdirSync(elsewhere);
			if (folder !== "bulk") mkdirSync(join(scratch, "bulk"));
			await symlink(elsewhere, join(scratch, folder));

			const went = await asking(made)(REMOTE, second);

			expect(why(went)).toContain(
				`${join(scratch, folder)}, where what it sends is awaited and lands, is a link`,
			);
			expect(asked).toEqual([]);
			expect(readdirSync(elsewhere)).toEqual([]);
		},
	);

	it.each([
		["a hook (hooks/reference-transaction)", "hooks/reference-transaction"],
		["a setting (alternateRefsCommand = /bin/true)", "config"],
	])(
		"asks nothing where the store holds %s the work tool never wrote",
		async (strange, file) => {
			const { made, asked } = road();
			const store = join(stores, "github.com", "harbour", "quay.git");
			await asking(made)(REMOTE, second);
			writeFileSync(
				join(store, file),
				`${readFileSync(join(store, "config"), "utf8")}\talternateRefsCommand = /bin/true\n`,
			);

			const went = await asking(made)(REMOTE, first);

			expect(why(went)).toContain(`${store}, the store this machine keeps`);
			expect(why(went)).toContain(
				`holds ${strange} that the work tool never wrote`,
			);
			expect(asked).toHaveLength(1);
		},
	);

	it("leaves what another ask of the same commit awaits where its own is refused", async () => {
		const awaited = join(scratch, "awaited", "kestrel", `${second}.bundle`);
		mkdirSync(join(scratch, "awaited", "kestrel"), { recursive: true });
		writeFileSync(awaited, "2147483648\n");
		const busy: HomeRoad = {
			home: async () => "kestrel",
			acts: async () => ({
				code: 255,
				stdout: "",
				stderr: "mycelium act: kestrel's node sends that file already",
			}),
		};

		const went = await asking(busy)(REMOTE, second);

		expect(why(went)).toContain("sends that file already");
		expect(lies(awaited), "the other ask's file is still awaited").toBe(true);
	});

	it("asks nothing for a commit the store holds already, and lays another beside it", async () => {
		const { made, asked } = road();
		await asking(made)(REMOTE, second);

		const again = await asking(made)(REMOTE, second);
		const other = await asking(made)(REMOTE, first);

		expect(again.kind).toBe("laid");
		expect(other.kind).toBe("laid");
		expect(asked).toHaveLength(2);
		const store = join(stores, "github.com", "harbour", "quay.git");
		expect(await git(store, "show", `${first}:fix.txt`)).toBe("one");
		expect(await git(store, "show", `${second}:fix.txt`)).toBe("two");
	});

	it("says a commit laid only once git's own upkeep of the store is over", async () => {
		const { made } = road();
		const store = join(stores, "github.com", "harbour", "quay.git");
		await asking(made)(REMOTE, second);

		// A second commit is a second pack, which git packs with the first
		// as the fetch ends, holding this lock for as long as it takes.
		const other = await asking(made)(REMOTE, first);

		expect(other.kind).toBe("laid");
		expect(
			lies(join(store, "objects", "maintenance.lock")),
			"git still packs the store that was said laid",
		).toBe(false);
	});

	it("lays nothing that is not what that machine said it handed over", async () => {
		const { made } = road({ lands: "spoiled" });

		const went = await asking(made)(REMOTE, second);

		expect(why(went)).toContain(
			"is not the file the person's own machine said it handed over",
		);
		expect(left()).toEqual([]);
		expect(
			lies(join(stores, "github.com", "harbour", "quay.git")),
			"no store is made for a commit that was not laid",
		).toBe(false);
	});

	it("says the file did not land where it waited its time out, and how to ask again", async () => {
		const { made, waited } = road({ lands: "never" });

		const went = await asking(made)(REMOTE, second);

		expect(why(went)).toContain("did not land on this machine");
		expect(why(went)).toContain("Ask again");
		expect(waited()).toBeGreaterThan(10);
		expect(left()).toEqual([]);
	});

	it("says what that machine said where it handed nothing over", async () => {
		const { made, record } = road({
			row: [...ROW, "--repo", "harbour/pier"],
		});

		const went = await asking(made)(REMOTE, second);

		expect(why(went)).toContain(
			'"harbour/quay is not on this machine\'s list of repositories a commit is carried from for another machine"',
		);
		expect(record).toMatchObject([{ ended: 3 }]);
		expect(left()).toEqual([]);
	});

	it.each([
		[
			"a session at no hypha's tip",
			{ scratch: undefined },
			REMOTE,
			"extends no hypha",
		],
		[
			"a strict session",
			{ strict: true },
			REMOTE,
			"this session is fenced strict",
		],
		[
			"a remote that is no repository's page",
			{},
			"/srv/git/quay.git",
			"names no repository on a host",
		],
	])("asks nothing for %s, and says why", async (_what, over, remote, said) => {
		const { made, asked } = road();

		const went = await asking(made, over)(remote, second);

		expect(why(went)).toContain(said);
		expect(asked).toEqual([]);
		expect(left()).toEqual([]);
	});

	it("asks nothing for a commit named by part of its id", async () => {
		const { made, asked } = road();

		const went = await asking(made)(REMOTE, second.slice(0, 12));

		expect(why(went)).toContain("its whole id");
		expect(asked).toEqual([]);
	});
});
