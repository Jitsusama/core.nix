/**
 * A session's end puts down every folder mirror running in its process,
 * so a copy of the harness a reload replaced holds no watch, clock or
 * feed of one.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it } from "vitest";
import { folderMirrors } from "../../../lib/internal/files/folder-mirror.ts";
import { startSession } from "./support/mesh.ts";

it("closes the feed of a mirror another module made, at the session's end", async () => {
	const dir = mkdtempSync(join(tmpdir(), "session-end-"));
	const feeds = { asked: 0, closed: 0 };
	const fed = folderMirrors<string>({
		suffix: ".txt",
		read: () => "",
		readOff: async () => "",
		feed: () => {
			feeds.asked += 1;
			return {
				close: () => {
					feeds.closed += 1;
				},
			};
		},
	})(dir);
	try {
		const { fire } = await startSession();
		fed.files();
		expect(feeds, "fed while its session runs").toEqual({
			asked: 1,
			closed: 0,
		});
		await fire("session_shutdown");
		expect(feeds, "put down with the session").toEqual({
			asked: 1,
			closed: 1,
		});
	} finally {
		rmSync(dir, { recursive: true, force: true });
	}
});
