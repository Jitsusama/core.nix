/**
 * How a scrubbed file is read off the thread: by one read that hands
 * its text over as it is made, to be parsed there and then. Read
 * through a file handle, a text waits whole while the handle closes on
 * the thread pool, and with sixty read at once each waited long enough
 * to be moved where only a collection of the whole heap finds it.
 */
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { scrubbedFiles } from "../../../../lib/internal/secrets/scrubbed-reread.ts";

const reads = vi.hoisted(() => ({ byCallback: 0, byHandle: 0 }));

// Each read counted by the road it took, and made as the real one makes it.
vi.mock("node:fs", async (real) => {
	const fs = await real<typeof import("node:fs")>();
	const readFile = (...asked: Parameters<typeof fs.readFile>) => {
		reads.byCallback += 1;
		return fs.readFile(...asked);
	};
	return { ...fs, readFile };
});
vi.mock("node:fs/promises", async (real) => {
	const fs = await real<typeof import("node:fs/promises")>();
	const readFile = (...asked: Parameters<typeof fs.readFile>) => {
		reads.byHandle += 1;
		return fs.readFile(...asked);
	};
	return { ...fs, readFile };
});

describe("a scrubbed file read off the thread", () => {
	let dir: string;

	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "scrubbed-off-"));
		reads.byCallback = 0;
		reads.byHandle = 0;
	});

	afterEach(() => {
		rmSync(dir, { recursive: true, force: true });
	});

	it("is read once, by the read that hands its text over as it is made", async () => {
		const path = join(dir, "a.txt");
		writeFileSync(path, "the mesh");
		const files = scrubbedFiles((text: string) => ({ line: text }), {});

		const read = await files.readOff(path);

		expect(read).toEqual({ line: "the mesh" });
		expect(reads.byCallback, "reads handed their text").toBe(1);
		expect(reads.byHandle, "reads through a file handle").toBe(0);
	});

	it("reads a file gone, or one its parse throws on, as nothing", async () => {
		const torn = join(dir, "torn.txt");
		writeFileSync(torn, "{");
		const files = scrubbedFiles(
			(text: string): { line: string } => JSON.parse(text),
			{},
		);

		expect(await files.readOff(join(dir, "gone.txt"))).toBeUndefined();
		expect(await files.readOff(torn)).toBeUndefined();
		// A path no read takes is refused as the read is asked for.
		expect(await files.readOff(join(dir, "a\0b.txt"))).toBeUndefined();
	});
});
