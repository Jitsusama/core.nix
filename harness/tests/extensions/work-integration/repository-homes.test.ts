/**
 * The folders a machine's settings name as homes of repositories, where
 * the work tool looks for a checkout of a repository named by its key
 * alone: a cloud machine's checkouts first, then the home folder's own.
 */

import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { repositoryHomesHere } from "../../../extensions/work-integration/repository-homes.ts";
import { roomTreesLink } from "../../../lib/internal/carry/arrival-place.ts";
import type { RoomLayout } from "../../../lib/internal/room/layout.ts";

let scratch = "";
let home = "";
let atoll: RoomLayout;

beforeEach(() => {
	scratch = realpathSync(mkdtempSync(join(tmpdir(), "homes-")));
	home = join(scratch, "home");
	mkdirSync(home);
	atoll = { root: join(scratch, "atoll"), store: "reef.git", repositories: [] };
});
afterEach(() => rmSync(scratch, { recursive: true, force: true }));

describe("the homes of repositories a machine's settings name", () => {
	it("are the home folder's own on a machine that is no cloud machine", () => {
		const [through = ""] = roomTreesLink() ?? [];

		expect(repositoryHomesHere(home, atoll)).toEqual([
			{ top: join(home, "src"), depth: 4 },
			{ top: join(home, through), depth: 1 },
		]);
	});

	it("open with a cloud machine's checkouts, where its disk is marked as one", () => {
		mkdirSync(join(atoll.root, "reef.git", "objects"), { recursive: true });
		mkdirSync(join(atoll.root, "trees"));

		expect(repositoryHomesHere(home, atoll)[0]).toEqual({
			top: join(atoll.root, "src"),
			depth: 4,
		});
		expect(repositoryHomesHere(home, atoll)).toHaveLength(3);
	});
});
