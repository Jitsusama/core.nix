/**
 * A test run's end takes back the links its sockets were named by, and
 * only its own.
 */

import {
	lstatSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, sep } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	MAX_SOCKET_PATH_BYTES,
	shortFolders,
	socketName,
} from "../../lib/internal/socket-name.ts";
import { clearSocketLinks, socketLinkFolders } from "./temp-root.ts";

describe("the links a test run's sockets were named by", () => {
	let base: string;
	let root: string;
	let short: string;

	beforeEach(() => {
		base = mkdtempSync(join(tmpdir(), "socket-links-"));
		root = join(base, "vitest-run-aaaaaa");
		short = join(base, "short");
		mkdirSync(root);
		mkdirSync(short, { mode: 0o700 });
	});

	afterEach(() => {
		rmSync(base, { recursive: true, force: true });
	});

	it("go at the run's end where they lead into its root, and no others stay behind them", () => {
		const other = join(base, "vitest-run-aaaaaab");
		mkdirSync(join(root, "deep"), { recursive: true });
		mkdirSync(other);
		symlinkSync(root, join(short, "to-the-root"));
		symlinkSync(join(root, "deep"), join(short, "into-the-root"));
		symlinkSync(join(root, "gone"), join(short, "into-what-has-gone"));
		// A root whose name only begins as this one's does is another run's.
		symlinkSync(other, join(short, "another-runs"));
		symlinkSync("/var/empty", join(short, "the-persons"));
		writeFileSync(join(short, "a-file"), "");
		mkdirSync(join(short, "a-folder"));

		expect(clearSocketLinks(root, [join(base, "never-made"), short])).toBe(3);

		expect(readdirSync(short).sort()).toEqual([
			"a-file",
			"a-folder",
			"another-runs",
			"the-persons",
		]);
	});

	it("lie only where the run's end looks, or under its root", () => {
		// The setup can't ask the harness where a worker's links go, so this
		// holds its own list to the harness's: a short folder it doesn't
		// name is one whose links a run would leave behind.
		const runRoot = tmpdir() + sep;
		expect(
			shortFolders().filter((folder) => !folder.startsWith(runRoot)),
			"the short folders outside the run's root",
		).toEqual(socketLinkFolders());
	});

	it("are the ones the harness makes for a socket past what an address holds", () => {
		const folder = join(root, "x".repeat(MAX_SOCKET_PATH_BYTES));
		mkdirSync(folder);
		// Where the harness itself puts it, since a short folder is one only
		// outside a session's temp folder, which this case's own lies in.
		const link = dirname(socketName(join(folder, "s.sock")));
		expect(
			lstatSync(link).isSymbolicLink(),
			"the socket is named through a link in a short folder",
		).toBe(true);

		expect(clearSocketLinks(root), "only this case's own").toBe(1);

		expect(() => lstatSync(link), "the link is gone").toThrow(/ENOENT/);
	});
});
