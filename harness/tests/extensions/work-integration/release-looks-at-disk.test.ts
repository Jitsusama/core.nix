/**
 * What release says of a tree whose folder still stands once its
 * release has answered.
 *
 * The tool said «Released» on its provider's word alone: a release
 * of a clean tree answered so on a cloud machine while the folder
 * stood whole, 71 GB of it, and the disk gave nothing back. It said
 * so too of a tree another removal held, whose provider it had asked
 * nothing. It now looks at the folder before it says the tree went.
 */

import { cpSync, existsSync, mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import {
	registerTreeProvider,
	type TreeProvider,
	unregisterTreeProvider,
} from "../../../lib/core/work/index.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { git } from "../../support/git-fixture.ts";
import { checkout, cut, scratchDir, work } from "./worked.ts";

/** The repository key the leaving provider serves. */
const LEFT = "test:worked/left";

/** What the leaving provider's release does next, and how often it ran. */
const leaving = { removes: false, released: 0 };

/** Whether the next release finds another removal holding the record. */
const held = vi.hoisted(() => ({ byAnother: false }));

vi.mock("../../../lib/core/work/memory.ts", async (importOriginal) => {
	const real =
		await importOriginal<typeof import("../../../lib/core/work/memory.ts")>();
	return {
		...real,
		createTreeMemory: (...args: Parameters<typeof real.createTreeMemory>) => {
			const memory = real.createTreeMemory(...args);
			const releaseHeldAlone = memory.releaseHeldAlone.bind(memory);
			memory.releaseHeldAlone = async (path, take, facts) => {
				if (!held.byAnother) return releaseHeldAlone(path, take, facts);
				// As under another removal's mark: our hold goes, no take runs.
				await memory.forgetUsAsHolder(path, facts);
				return 0;
			};
			return memory;
		},
	};
});

/** Cuts a copy of the test's repository, and answers a release as done. */
const LEAVING: TreeProvider = {
	id: "leaving",
	specificity: 1_000,
	appliesTo: (asked) => asked.key === LEFT,
	ensure: async (request) => {
		const into = join(scratchDir(), "left");
		const path = join(into, request.purpose);
		mkdirSync(into, { recursive: true });
		cpSync(checkout(), path, { recursive: true });
		if (request.intent !== "snapshot") {
			await git(path, "checkout", "-q", "-b", request.branch);
		}
		return { path };
	},
	release: async (tree) => {
		leaving.released += 1;
		if (leaving.removes) rmSync(tree.path, { recursive: true, force: true });
	},
};

/** A tree the leaving provider cut, by its key and path. */
async function cutLeft(): Promise<{ key: string; path: string }> {
	const { details } = await work({
		action: "tree",
		repo: LEFT,
		purpose: "left",
		branch: "left",
	});
	const { key, path } = details;
	if (typeof key !== "string" || typeof path !== "string") {
		throw new Error(`the cut answered no tree: ${JSON.stringify(details)}`);
	}
	return { key, path };
}

beforeEach(() => {
	leaving.removes = false;
	leaving.released = 0;
	registerTreeProvider(LEAVING);
});

afterEach(() => {
	held.byAnother = false;
	unregisterTreeProvider(LEAVING.id);
});

describe("releasing a tree, the folder looked at after", () => {
	it("says the folder stands where its provider answered as done and left it", async () => {
		const { key, path } = await cutLeft();

		const released = await work({ action: "release", tree: key });

		expect(released.text).toBe(
			`${GLYPH.refused} ${key} is not released: its provider, leaving, answered the release as done, but its folder still stands at ${displayPath(path)}, holding 2 entries at its top, its .git among them. Its record is kept, so it is still listed and still held here. Release it again; where its folder stands after that too, the fault is in that provider's release, so say this to whoever keeps the leaving provider.`,
		);
		expect(released.details, "what the answer carries").toEqual({
			error: released.text,
			ok: false,
			stands: path,
			provider: "leaving",
			held: true,
		});
		expect(existsSync(path), "the tree's folder").toBe(true);
	});

	it("keeps the tree named, so a second release reaches its provider", async () => {
		const { key, path } = await cutLeft();
		await work({ action: "release", tree: key });
		expect((await work({})).details, "the trees held after").toEqual({
			ok: true,
			held: 1,
		});
		leaving.removes = true;

		const again = await work({ action: "release", tree: key });

		expect(leaving.released, "releases its provider was asked for").toBe(2);
		expect(again.text).toBe(`${GLYPH.named} Released ${key}.`);
		expect(again.details).toEqual({ ok: true, released: key });
		expect(existsSync(path), "the tree's folder").toBe(false);
		expect((await work({})).details, "the trees held at the end").toEqual({
			ok: true,
			held: 0,
		});
	});

	it("says Released, as it did, where the folder is gone", async () => {
		const { key, path } = await cut();

		const released = await work({ action: "release", tree: key });

		expect(released.text).toBe(`${GLYPH.named} Released ${key}.`);
		expect(released.details).toEqual({ ok: true, released: key });
		expect(existsSync(path), "the tree's folder").toBe(false);
	});

	it("says the folder stands where another removal held the tree and its provider was asked nothing", async () => {
		const { key, path } = await cutLeft();
		held.byAnother = true;

		const released = await work({ action: "release", tree: key });

		expect(leaving.released, "releases its provider was asked for").toBe(0);
		expect(released.text).toBe(
			`${GLYPH.named} ${key} is no longer held here, but it is not gone: another removal holds its record, a sweep's or another session's release, so this release asked its provider nothing. Its folder still stands at ${displayPath(path)}, holding 2 entries at its top, its .git among them, and its record stands until that removal ends. List the trees held to see whether it went; where it is still listed once that removal has ended, release it again.`,
		);
		expect(released.details, "what the answer carries").toEqual({
			ok: true,
			released: key,
			stands: path,
			removal: "another's",
		});
	});
});
