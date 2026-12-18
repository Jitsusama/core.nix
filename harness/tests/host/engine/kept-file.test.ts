/**
 * The log a host writes for a conversation held before its first message,
 * so a restart brings that conversation back rather than another.
 */

import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { keptFile } from "../../../host/engine/kept-file.ts";

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "kept-file-"));
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/**
 * A new conversation as pi 1.10 leaves it before its first message: its
 * file named in a folder nothing has made yet. The pi this package tests
 * on makes the folder as it names the file, so the folder is taken away.
 */
function unwrittenInAFolderNotYetMade(): SessionManager {
	const manager = SessionManager.create(join(dir, "work"), join(dir, "logs"));
	rmSync(join(dir, "logs"), { recursive: true, force: true });
	return manager;
}

describe("keptFile", () => {
	it("writes the log of a conversation whose folder pi hasn't made yet, and opens it as the same conversation", () => {
		const manager = unwrittenInAFolderNotYetMade();
		const file = manager.getSessionFile() ?? "";
		expect(existsSync(dirname(file)), "the folder stands unmade").toBe(false);

		const kept = keptFile({ SessionManager }, manager);

		expect(kept.getSessionFile()).toBe(file);
		expect(kept.getSessionId()).toBe(manager.getSessionId());
		const written = readFileSync(file, "utf8").trim().split("\n");
		expect(JSON.parse(written[0] ?? "{}")).toMatchObject({
			type: "session",
			id: manager.getSessionId(),
		});
	});

	it("leaves a log pi already wrote as pi wrote it", () => {
		const manager = SessionManager.create(join(dir, "work"), join(dir, "logs"));
		const first = keptFile({ SessionManager }, manager);
		const file = first.getSessionFile() ?? "";
		const before = readFileSync(file, "utf8");

		const again = keptFile({ SessionManager }, first);

		expect(again).toBe(first);
		expect(readFileSync(file, "utf8")).toBe(before);
	});
});
