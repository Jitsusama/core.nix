/**
 * What holds the idle clock's park of a worker machine's session for
 * its wake: a flag its starter named that the wake would drop, a
 * folder gone, a sprout's tree moved off its branch, and a wake
 * nothing says begins where its conversation was made; over real
 * folders. And an answer kept only
 * while it holds the park.
 */

import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { FOLDER_GONE } from "../../../../lib/internal/reload/laid.ts";
import {
	keptWhileHeld,
	WAKE_BEGINS_UNTOLD,
	type Woken,
	wakeAstray,
	wakeDrops,
} from "../../../../lib/internal/session/worker-clock.ts";

const NAME = "sprout-1796760210339-73680d05";
/** A worker machine that says a wake begins where the conversation was made. */
const TOLD = { PI_ROOM_BEGINS_WHERE_HELD: "1" };

let root: string;

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "worker-clock-")));
	mkdirSync(join(root, "sessions"));
	writeFileSync(join(root, "sessions", "session.jsonl"), "");
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/**
 * What a worker machine's launcher gave every session there on 16
 * December, before its starter's own words.
 */
const LAUNCHED = [
	"--no-extensions",
	"--no-approve",
	"--session-dir",
	"/sessions",
	"-e",
	"/harness",
	"-e",
	"builtin:tool-search",
	"--skill",
	"/skills",
	"--tools",
	"+codemode,+tool_search",
];

/** A session in `folder`, started plainly, its record where a start reads. */
const seat = (folder: string, more: Partial<Woken> = {}): Woken => ({
	args: [],
	folder,
	record: join(root, "sessions", "session.jsonl"),
	reads: join(root, "sessions"),
	...more,
});

/** A folder in a tree its worker machine cut as {@link NAME}, on `branch`. */
function treeOn(branch: string): string {
	const src = join(root, `w-${NAME}`, "src");
	mkdirSync(join(src, ".git"), { recursive: true });
	writeFileSync(join(src, ".git", "HEAD"), `ref: refs/heads/${branch}\n`);
	return src;
}

describe("a wake of a worker machine's session the clock would park", () => {
	it("comes back as itself where its worker machine says where a wake begins", () => {
		expect(wakeAstray(seat(root), TOLD)).toBeUndefined();
	});

	it("comes back as itself in its sprout's tree, on its sprout's branch", () => {
		expect(wakeAstray(seat(treeOn(NAME)), {})).toBeUndefined();
	});

	it("does not where nothing says its wake begins where its conversation was made", () => {
		expect(wakeAstray(seat(root), {})).toBe(WAKE_BEGINS_UNTOLD);
	});

	it.each([
		{ told: "though its worker machine says where a wake begins", env: TOLD },
		{ told: "with no such word", env: {} },
	])(
		"does not where its sprout's tree stands on another branch, $told",
		({ env }) => {
			expect(wakeAstray(seat(treeOn("a-work-branch")), env)).toBe(
				`its tree was cut as ${NAME} and stands on a-work-branch, which a start made again would not take, and would begin outside it`,
			);
		},
	);

	it("comes back as itself once the file its machine lays says where a wake begins", () => {
		const says = join(root, "says");
		expect(wakeAstray(seat(root), {}, says)).toBe(WAKE_BEGINS_UNTOLD);

		writeFileSync(says, "begins-where-held\n");

		expect(wakeAstray(seat(root), {}, says)).toBeUndefined();
	});

	it("does not where that file says nothing of it, though its environment does", () => {
		const says = join(root, "says");
		writeFileSync(says, "keeps-sessions\n");

		expect(wakeAstray(seat(root), TOLD, says)).toBe(WAKE_BEGINS_UNTOLD);
	});

	it("does not where the folder it runs in is gone", () => {
		expect(wakeAstray(seat(join(root, "removed")), TOLD)).toBe(FOLDER_GONE);
	});

	it("comes back as itself started with its launcher's words, its id and its model", () => {
		const started = seat(root, {
			args: [
				...LAUNCHED,
				"--session",
				"0a1b2c3d",
				"--model",
				"a/b",
				"--thinking",
				"low",
			],
		});

		expect(wakeAstray(started, TOLD)).toBeUndefined();
	});

	it.each([
		{ named: "no tools", words: ["--no-tools"], drops: "--no-tools" },
		{
			named: "a palette of its own, after its launcher's",
			words: ["-t", "read"],
			drops: "-t",
		},
		{
			named: "no skills and a mode",
			words: ["--no-skills", "--mode", "json"],
			drops: "--no-skills, --mode",
		},
	])(
		"does not where its starter named $named, which a wake drops, said first",
		({ words, drops }) => {
			const started = seat(join(root, "removed"), {
				args: [...LAUNCHED, "--model", "a/b", ...words],
			});

			expect(wakeAstray(started, TOLD)).toBe(`its wake would drop ${drops}`);
		},
	);

	it("reads a palette as its starter's where its launcher gave none", () => {
		expect(wakeDrops(["--tools", "read"]), "the launcher's one").toEqual([]);
		expect(
			wakeDrops(["--tools", "+codemode", "--tools", "read"]),
			"the second is its starter's",
		).toEqual(["--tools"]);
	});
});

describe("an answer kept while it holds the park", () => {
	it("is asked once in its time while it holds, and afresh once that is past", () => {
		let at = 0;
		let asked = 0;
		const kept = keptWhileHeld(
			() => {
				asked += 1;
				return "a window is joined";
			},
			300_000,
			() => at,
		);

		expect(kept()).toBe("a window is joined");
		at += 299_999;
		expect(kept()).toBe("a window is joined");
		expect(asked, "within its time").toBe(1);

		at += 1;
		kept();
		expect(asked, "once it is past").toBe(2);
	});

	it("is asked afresh each time while it lets the park go", () => {
		let asked = 0;
		const kept = keptWhileHeld(
			() => {
				asked += 1;
				return undefined;
			},
			300_000,
			() => 0,
		);

		expect(kept()).toBeUndefined();
		expect(kept()).toBeUndefined();
		expect(asked).toBe(2);
	});
});
