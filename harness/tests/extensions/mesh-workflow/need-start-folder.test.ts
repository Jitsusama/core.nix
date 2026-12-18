/**
 * A need's start asked of a cloud machine from a folder that machine
 * hasn't: what the node is asked the second time, what the cell is
 * told of the repository its asker worked in, and the starts asked
 * once.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type NeedStartAsked,
	startCellFor,
} from "../../../extensions/mesh-workflow/tools/need-start.ts";
import { type Asked, inTurn, STARTED } from "../../lib/mesh/support/sprout.ts";

/** A need about the launcher's fonts, asked by 8XK2PQ. */
const fonts: NeedStartAsked = {
	need: "8XK2PQ/mxp1.abc",
	asker: "8XK2PQ",
	words: ["launcher", "fonts"],
	about: "launcher fonts",
	text: "Who keeps the launcher's fonts?",
	intent: "question",
	at: Date.UTC(2026, 11, 16, 12, 0, 0),
};

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "need-start-folder-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** A session's environment at a node's own socket, which stands. */
const ownEnv = (): NodeJS.ProcessEnv => {
	mkdirSync(join(dir, "mycelium"), { recursive: true });
	writeFileSync(join(dir, "mycelium", "work.sock"), "");
	return { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: dir };
};

/** A worker's session's environment: its node's door for it. */
const workersEnv = (): NodeJS.ProcessEnv => ({
	MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock",
	MYCELIUM_REALM: "work",
	XDG_RUNTIME_DIR: dir,
});

/**
 * A checkout of reef/kelp under this case's folder, as the machine its
 * asker sits at holds one: a folder no cloud machine has.
 */
const kelpCheckout = (): string => {
	const checkout = join(dir, "trees", "kelp-fonts");
	mkdirSync(join(checkout, ".git"), { recursive: true });
	writeFileSync(
		join(checkout, ".git", "config"),
		'[remote "origin"]\n\turl = git@github.com:reef/kelp.git\n',
	);
	return checkout;
};

/** A folder under this case's that is in no checkout. */
const plainFolder = (): string => {
	const folder = join(dir, "notes");
	mkdirSync(folder, { recursive: true });
	return folder;
};

/** What a cloud machine's node answers a start naming a folder it hasn't. */
const noSuchFolder = (folder: string) => ({
	code: 1,
	stdout: `${JSON.stringify({ Err: `skiff has no folder ${folder}, which the start names` })}\n`,
	stderr: "",
});

/** A cell begun, as a node asked at its own socket answers. */
const began = { code: 0, stdout: STARTED, stderr: "" };

/** The folder each ask named, by its flag. */
const foldersOf = (asked: readonly Asked[]): string[][] =>
	asked.map((one) => one.args.filter((word) => word.startsWith("--in=")));

/** The seed each ask handed, its last word. */
const seedsOf = (asked: readonly Asked[]): string[] =>
	asked.map((one) => one.args.at(-1) ?? "");

describe("a need's start from a folder no cloud machine has", () => {
	it("asks again for no repository, a cloud machine both times, and keeps the cell as started", async () => {
		const node = inTurn([noSuchFolder("trees/kelp-fonts"), began]);

		const came = await startCellFor(fonts, {
			dir,
			cwd: kelpCheckout(),
			run: node.run,
			env: ownEnv(),
		});

		expect(came.went, "a cell began").toBe("started");
		expect(foldersOf(node.asked)).toEqual([[], ["--in=none"]]);
		expect(node.asked.map((one) => one.args.includes("--need=cloud"))).toEqual([
			true,
			true,
		]);
	});

	it("tells the cell begun in none which repository its asker worked in, and nothing of one the first time", async () => {
		const node = inTurn([noSuchFolder("trees/kelp-fonts"), began]);

		await startCellFor(fonts, {
			dir,
			cwd: kelpCheckout(),
			run: node.run,
			env: ownEnv(),
		});

		const [first, second] = seedsOf(node.asked);
		expect(first).not.toContain("github:reef/kelp");
		expect(second).toContain(
			"cut a tree of it first (work tree, repo github:reef/kelp).",
		);
	});

	it("asks again for no repository, telling of none, where the folder is in no checkout", async () => {
		const node = inTurn([noSuchFolder("notes"), began]);

		const came = await startCellFor(fonts, {
			dir,
			cwd: plainFolder(),
			run: node.run,
			env: ownEnv(),
		});

		expect(came.went, "a cell began").toBe("started");
		expect(foldersOf(node.asked)).toEqual([[], ["--in=none"]]);
		const [first, second] = seedsOf(node.asked);
		expect(second, "the same words both times").toBe(first);
	});

	it("says the second refusal where the cloud machine refuses that too, and asks no third time", async () => {
		const nowhere = "nowhere: no provider offers a machine";
		const node = inTurn([
			noSuchFolder("trees/kelp-fonts"),
			{ code: 1, stdout: `${JSON.stringify({ Err: nowhere })}\n`, stderr: "" },
			began,
		]);

		const came = await startCellFor(fonts, {
			dir,
			cwd: kelpCheckout(),
			run: node.run,
			env: ownEnv(),
		});

		expect(came).toHaveProperty("reason", expect.stringContaining(nowhere));
		expect(node.asked, "asked twice").toHaveLength(2);
	});

	it("asks once at a worker's door, whose node begins a lane in a tree of its own", async () => {
		const node = inTurn([noSuchFolder("trees/kelp-fonts"), began]);

		const came = await startCellFor(fonts, {
			dir,
			cwd: kelpCheckout(),
			run: node.run,
			env: workersEnv(),
			mints: () => undefined,
		});

		expect(came.went).toBe("unstarted");
		expect(node.asked, "asked once").toHaveLength(1);
	});

	it("asks once where the cloud machine refuses for anything but its folder", async () => {
		const node = inTurn([
			{
				code: 1,
				stdout: `${JSON.stringify({ Err: "nowhere: osprey isn't a cloud machine" })}\n`,
				stderr: "",
			},
			began,
		]);

		const came = await startCellFor(fonts, {
			dir,
			cwd: kelpCheckout(),
			run: node.run,
			env: ownEnv(),
		});

		expect(came.went).toBe("unstarted");
		expect(node.asked, "asked once").toHaveLength(1);
	});
});
