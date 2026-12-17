/**
 * What a machine's launcher says, read from the file the machine lays
 * as it is asked, and from the environment only where none is laid.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir, userInfo } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { beginsElsewhere } from "../../../../lib/internal/reload/begins-held.ts";
import { KEEPS_SESSIONS } from "../../../../lib/internal/reload/laid.ts";
import {
	LAUNCHER_SAYS,
	launcherFile,
	launcherReadFrom,
	launcherSays,
	useLauncherFileForTests,
} from "../../../../lib/internal/reload/launcher-says.ts";
import { treeMoved } from "../../../../lib/internal/reload/sprout-tree.ts";

/** A launcher that said, as the session began, that it keeps one. */
const BEGAN = { [KEEPS_SESSIONS.began]: "1" };
const NAME = "sprout-1796760210339-73680d05";

let root: string;
let file: string;

/** Whether a launcher says it keeps one, in words a failure can say. */
const keeps = (env: NodeJS.ProcessEnv, at: string = file) =>
	launcherSays(KEEPS_SESSIONS, env, at) ? "said" : "not said";

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "launcher-says-"));
	file = join(root, "says");
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

describe("the file a machine lays of what its launcher says", () => {
	it("is read from one fixed path, which no variable names", () => {
		expect(LAUNCHER_SAYS).toBe("/etc/pi-launcher/says");
	});

	it("is never the machine's own under test, unless a test says so", () => {
		const under = launcherFile();
		expect(under).not.toBe(LAUNCHER_SAYS);

		useLauncherFileForTests(undefined);

		try {
			expect(launcherFile()).toBe(LAUNCHER_SAYS);
		} finally {
			useLauncherFileForTests(under);
		}
	});

	it("says a word that stands alone on a line, whatever the environment says", () => {
		writeFileSync(file, "keeps-sessions\n");

		expect(keeps({})).toBe("said");
		expect(launcherReadFrom(file)).toBe("file");
	});

	it("is read anew each time it is asked", () => {
		writeFileSync(file, "");
		expect(keeps(BEGAN)).toBe("not said");

		writeFileSync(file, "keeps-sessions\n");

		expect(keeps(BEGAN)).toBe("said");
	});

	it.each([
		["among the others, in any order", "cut-takes-moved\nkeeps-sessions\n"],
		["with blanks around it", "  keeps-sessions \t\r\n"],
		["with no line's end after it", "keeps-sessions"],
		["among lines it skips", "# what it says\n\nkeeps-sessions\n"],
		["beside a word from a later launcher", "keeps-more\nkeeps-sessions\n"],
	])("says a word %s", (_how, holds) => {
		writeFileSync(file, holds);

		expect(keeps({})).toBe("said");
	});

	it.each([
		["is empty", ""],
		["says only other words", "begins-carried\ncut-takes-moved\n"],
		["gives it a value", "keeps-sessions=1\n"],
		["says more on its line", "keeps-sessions 1\n"],
		["says it after a #", "# keeps-sessions\n"],
		["says it in other letters", "KEEPS-SESSIONS\n"],
	])(
		"takes a word back where it %s, though the environment says it",
		(_how, holds) => {
			writeFileSync(file, holds);

			expect(keeps(BEGAN)).toBe("not said");
			expect(launcherReadFrom(file)).toBe("file");
		},
	);
});

describe("a machine that lays no such file", () => {
	it("says what the session's environment began with", () => {
		expect(keeps(BEGAN)).toBe("said");
		expect(keeps({})).toBe("not said");
		expect(launcherReadFrom(file)).toBe("began");
	});

	it("says so too where the folder it would lie in isn't there", () => {
		const within = join(root, "no-folder", "says");

		expect(keeps(BEGAN, within)).toBe("said");
	});

	it.each([
		["no", "0"],
		["yes in another word", "true"],
		["so with more", "1 "],
	])("does not say a word its environment says %s", (_what, said) => {
		const env = { [KEEPS_SESSIONS.began]: said };

		expect(keeps(env)).toBe("not said");
	});
});

describe("something laid there that can't be read", () => {
	const laid: [string, () => void][] = [
		["a folder", () => mkdirSync(file)],
		["a link that leads nowhere", () => symlinkSync(join(root, "gone"), file)],
		[
			"more than a few lines",
			() => writeFileSync(file, `keeps-sessions\n${"#".repeat(4096)}\n`),
		],
	];

	it.each(laid)(
		"says nothing, though the environment says it: %s",
		(_what, lay) => {
			lay();

			expect(keeps(BEGAN)).toBe("not said");
			expect(launcherReadFrom(file)).toBe("nowhere");
		},
	);

	// Root reads whatever a mode holds back.
	it.skipIf(userInfo().uid === 0)(
		"says nothing where its mode holds this account back",
		() => {
			writeFileSync(file, "keeps-sessions\n");
			chmodSync(file, 0o000);

			expect(keeps(BEGAN)).toBe("not said");
			expect(launcherReadFrom(file)).toBe("nowhere");
		},
	);
});

describe("where a start made again begins, by the file", () => {
	/** A plain session nothing else vouches for. */
	const plain = () => ({
		folder: root,
		record: join(root, "sessions", "log.jsonl"),
		reads: join(root, "sessions"),
	});

	it("is where the conversation was made once the file says so", () => {
		writeFileSync(file, "begins-where-held\n");

		expect(beginsElsewhere(plain(), {}, file)).toBeUndefined();
	});

	it("may be elsewhere where the file doesn't, though the environment does", () => {
		writeFileSync(file, "keeps-sessions\n");
		const env = { PI_ROOM_BEGINS_WHERE_HELD: "1" };

		expect(beginsElsewhere(plain(), env, file)).toBeDefined();
	});
});

describe("which tree a start made again takes, by the file", () => {
	/** A folder in a tree cut as {@link NAME} that stands on another branch. */
	function moved(): string {
		const src = join(root, `w-${NAME}`, "src");
		mkdirSync(join(src, ".git", "refs", "heads"), { recursive: true });
		writeFileSync(join(src, ".git", "HEAD"), "ref: refs/heads/other\n");
		writeFileSync(
			join(src, ".git", "refs", "heads", NAME),
			`${"e4".repeat(20)}\n`,
		);
		return src;
	}

	it("is one that has moved once the file says its cut takes it", () => {
		writeFileSync(file, "cut-takes-moved\n");

		expect(treeMoved(moved(), {}, file)).toBeUndefined();
	});

	it("is not where the file doesn't, though the environment does", () => {
		writeFileSync(file, "");
		const env = { PI_ROOM_CUT_TAKES_MOVED: "1" };

		expect(treeMoved(moved(), env, file)).toContain("stands on other");
	});
});
