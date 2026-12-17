/**
 * What a carry does with the checkout its session was started in
 * once each file never added that would go is read for a credential
 * (credential-files.ts): through real git, with a read each case
 * stands in for, which file is asked of, which stays out of the
 * patch, what the session is told, and what is named as gone.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { ReadsCredentials } from "../../../../lib/internal/carry/credential-files.ts";
import { startFolderRead } from "../../../../lib/internal/carry/start-folder.ts";
import {
	saidOfStart,
	startTakenBy,
} from "../../../../lib/internal/carry/start-taken.ts";
import { exec, removeAll } from "./support/machines.ts";
import { moment, started as startedIn, write } from "./support/start.ts";

/** The folders a case makes, each removed once it ends. */
const made: string[] = [];
afterEach(() => {
	vi.restoreAllMocks();
	return removeAll(made);
});

/** A checkout a session was started in, and the places it is judged against. */
const started = (largest?: number) => startedIn(made, largest);

/**
 * A read that keeps back, of the files it is asked of, `matched` as
 * holding a credential and `unread` as read by nothing for `why`,
 * and what it was asked of.
 */
function keeping(
	matched: readonly string[],
	unread: readonly string[] = [],
	why = "gitleaks ended badly",
) {
	const asked: string[][] = [];
	const reads: ReadsCredentials = async (_top, names) => {
		asked.push([...names]);
		const holds = matched.filter((name) => names.includes(name));
		const none = unread.filter((name) => names.includes(name));
		if (holds.length + none.length === 0) return undefined;
		return {
			matched: holds.length,
			unread: none.length,
			...(none.length === 0 ? {} : { why }),
			names: [...holds, ...none],
		};
	};
	return { reads, asked };
}

describe("the checkout a session was started in, read for a credential before its carry takes it", () => {
	it("asks of the files that would go and no older one, leaves one read as a credential out of its patch, and names it to the session", async () => {
		const { tree, places, home } = await started();
		write(tree, "old.txt");
		const began = await moment();
		write(tree, "new.txt", "key.pem");
		const { reads, asked } = keeping(["key.pem"]);

		const start = await startTakenBy(
			"s-1",
			tree,
			[],
			{ ...places, began, reads },
			exec,
		);

		expect(asked, "asked once, of what would go").toEqual([
			["key.pem", "new.txt"],
		]);
		expect(start).toMatchObject({
			folder: tree,
			inside: ["old.txt", "key.pem"],
			added: 1,
			kept: { matched: 1, unread: 0, names: ["key.pem"] },
			went: [{ name: "new.txt", bytes: 8 }],
			read: true,
		});
		expect(
			start !== undefined && "went" in start ? start.went?.[0]?.lay : "",
			"as it lay before it was read, which its patch holds it to",
		).toMatch(/^\d+:8:\d+:\d+$/);
		if (start === undefined) throw new Error("the checkout wasn't taken");
		const said = saidOfStart(start, home);
		expect(said).toContain("its changes, 1 file never added among them,");
		expect(said).toContain(
			'Of its files never added that would have gone, 1 read as holding a credential, so it stayed in the checkout and went with no carry. Its name, as the checkout gives it and nothing checked: "key.pem". Ask for it where it is needed.',
		);
	});

	it("leaves a file nothing could read where it lies, and says why", async () => {
		const { tree, places, home } = await started();
		write(tree, "new.txt", "key.pem", "big.bin", "odd.bin");
		const { reads } = keeping(
			["key.pem"],
			["big.bin", "odd.bin"],
			"gitleaks took longer than 30 seconds",
		);

		const start = await startTakenBy(
			"s-1",
			tree,
			[],
			{ ...places, began: 0, reads },
			exec,
		);

		expect(start).toMatchObject({
			inside: ["key.pem", "big.bin", "odd.bin"],
			added: 1,
			went: [{ name: "new.txt", bytes: 8 }],
		});
		if (start === undefined) throw new Error("the checkout wasn't taken");
		expect(saidOfStart(start, home)).toContain(
			'Of its files never added that would have gone, 1 read as holding a credential and 2 couldn\'t be read for one (gitleaks took longer than 30 seconds), so they stayed in the checkout and went with no carry. Their names, as the checkout gives them and nothing checked: "key.pem", "big.bin", "odd.bin". Ask for one where it is needed.',
		);
	});

	it("counts no file kept back toward the most a carry takes of files never added", async () => {
		const { tree, places } = await started(64);
		write(tree, "new.txt");
		writeFileSync(join(tree, "key.pem"), "k".repeat(4096));
		const { reads } = keeping(["key.pem"]);

		expect(
			await startFolderRead(exec, tree, { ...places, began: 0, reads }),
		).toMatchObject({ kind: "brought", added: 1 });
	});

	it("takes nothing of a checkout whose every file never added is kept back, and tells the session which", async () => {
		const { tree, places, home } = await started();
		write(tree, "key.pem");
		const { reads } = keeping(["key.pem"]);
		const kept = { matched: 1, unread: 0, names: ["key.pem"] };

		expect(
			await startFolderRead(exec, tree, { ...places, began: 0, reads }),
			"read as holding nothing a carry takes",
		).toEqual({
			kind: "clean",
			why: "It holds nothing a carry takes: a remote has every commit of its branch, no file git tracks in it is changed, and its 1 file never added that would have gone reads as holding a credential or went unread for one.",
			left: { count: 0, names: [], since: "unknown", folder: tree, kept },
		});
		const start = await startTakenBy(
			"s-1",
			tree,
			[],
			{ ...places, began: 0, reads },
			exec,
		);
		expect(
			start,
			"so it stays, said, with what was kept for its done file",
		).toEqual({
			folder: tree,
			kept,
			stays:
				'It holds no commit of its own and no change to a file git tracks for a carry to take. Of its files never added that would have gone, 1 read as holding a credential, so it stayed in the checkout and went with no carry. Its name, as the checkout gives it and nothing checked: "key.pem". Ask for it where it is needed.',
		});
		if (start === undefined) throw new Error("nothing was said of it");
		expect(saidOfStart(start, home)).toContain("its carry took nothing of it");
	});

	it("says both of a checkout that holds only older files and files kept back", async () => {
		const { tree, places } = await started();
		write(tree, "old.txt");
		const began = await moment();
		write(tree, "key.pem");
		const { reads } = keeping([], ["key.pem"]);

		const read = await startFolderRead(exec, tree, {
			...places,
			began,
			reads,
		});

		expect(read).toMatchObject({
			kind: "clean",
			why: "It holds nothing a carry takes: a remote has every commit of its branch, no file git tracks in it is changed, and its 1 file never added lay there before its session began and its 1 file never added that would have gone reads as holding a credential or went unread for one.",
			left: { count: 1, names: ["old.txt"], kept: { unread: 1 } },
		});
	});

	it("reads none where its carry makes no read, and names every file that goes with its bytes", async () => {
		const { tree, places } = await started();
		write(tree, "new.txt", "key.pem");

		const start = await startTakenBy(
			"s-1",
			tree,
			[],
			{ ...places, began: 0 },
			exec,
		);

		expect(start).toMatchObject({
			inside: [],
			added: 2,
			went: [
				{ name: "key.pem", bytes: 8 },
				{ name: "new.txt", bytes: 8 },
			],
		});
		expect(start, "and none is kept back").not.toHaveProperty("kept");
		expect(start, "nor is its patch held to what was read").not.toHaveProperty(
			"read",
		);
	});

	// A slow gitleaks has its own clock: the minute git's reads have in
	// all is none of it, so the carry is refused for no read.
	it("gives the read its own time, and none of the minute git's reads have in all", async () => {
		const { tree, places } = await started();
		write(tree, "new.txt");
		const real = Date.now.bind(Date);
		let slow = 0;
		const clock = vi.spyOn(Date, "now").mockImplementation(() => real() + slow);
		const reads: ReadsCredentials = async () => {
			slow += 61_000;
			return undefined;
		};

		const read = await startFolderRead(exec, tree, {
			...places,
			began: 0,
			reads,
		});
		clock.mockRestore();

		expect(read).toMatchObject({ kind: "brought", added: 1 });
	});

	it("refuses a checkout where more files stay than a patch leaves out by name", async () => {
		const { tree, places } = await started();
		write(tree, "new.txt");
		const names = Array.from({ length: 20_001 }, (_, nth) => `kept-${nth}`);
		const reads: ReadsCredentials = async () => ({
			matched: 0,
			unread: names.length,
			why: "gitleaks ended badly",
			names,
		});

		const read = await startFolderRead(exec, tree, {
			...places,
			began: 0,
			reads,
		});

		expect(read).toEqual({
			kind: "refused",
			why: "It holds 20001 files never added that stay, for their age, as read for a credential or as unread for one (gitleaks ended badly), more than the 20000 a carry leaves out by name: have git ignore them, or move them out, first.",
		});
	});
});
