/**
 * A scratch packed while another hand moves what the walk found
 * (lib/internal/carry/scratch-packed.ts). A fenced command of the
 * quest may write its scratch, and a carry reads as the account, so
 * a link put where a folder stood, after the walk and before a file
 * under it is opened, would have the carry read a file the fence
 * hides into an archive the command reads where it lands. No file
 * reached through such a link goes.
 */

import { renameSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { folder, removeAll } from "./support/machines.ts";
import { heldIn, linked, wrote } from "./support/scratch-archive.ts";

const hand = vi.hoisted(() => ({
	/** What another hand does once, before a file ending so is opened. */
	before: undefined as
		| undefined
		| { readonly ends: string; readonly does: () => void },
}));

vi.mock("node:fs/promises", async (original) => {
	const real = await original<typeof import("node:fs/promises")>();
	return {
		...real,
		open: (...asked: Parameters<typeof real.open>) => {
			const wait = hand.before;
			if (wait !== undefined && String(asked[0]).endsWith(wait.ends)) {
				hand.before = undefined;
				wait.does();
			}
			return real.open(...asked);
		},
	};
});

const NAME = "0199aaaa-0000-7000-8000-00000000000a.scratch.tar";

const made: string[] = [];
let packScratch: typeof import("../../../../lib/internal/carry/scratch-packed.ts").packScratch;

beforeEach(async () => {
	// Read afresh, so the packing's own file calls are the ones above.
	vi.resetModules();
	({ packScratch } = await import(
		"../../../../lib/internal/carry/scratch-packed.ts"
	));
});

afterEach(() => {
	hand.before = undefined;
	removeAll(made);
});

describe("a scratch packed while a folder of it is swapped for a link", () => {
	it("takes no file reached through the link, and names it as staying", async () => {
		const scratch = folder(made, "scratch");
		const into = folder(made, "staging");
		const outside = folder(made, "outside");
		wrote(scratch, "labs/held.txt", "mine\n");
		wrote(scratch, "notes.md", "mine\n");
		wrote(outside, "held.txt", "theirs\n");
		hand.before = {
			ends: "/labs/held.txt",
			does: () => {
				renameSync(join(scratch, "labs"), join(scratch, "labs-moved"));
				linked(scratch, "labs", outside);
			},
		};

		const said = await packScratch({ scratch, into, name: NAME, taken: [] });

		expect(hand.before).toBeUndefined();
		expect(heldIn(join(into, NAME))).toEqual({
			labs: "/",
			"notes.md": "mine\n",
		});
		expect(said).toMatchObject({
			files: 1,
			// Its bytes as the walk read them: it was weighed before it moved.
			stayed: [
				{
					path: "labs/held.txt",
					why: "not where the walk found it",
					bytes: 5,
				},
			],
			stayedNeededBytes: 5,
		});
	});

	it("takes none reached so in the quest's folder under another root, and names it under that folder", async () => {
		const scratch = folder(made, "scratch");
		const into = folder(made, "staging");
		const apart = folder(made, "apart");
		const outside = folder(made, "outside");
		wrote(apart, "labs/held.txt", "mine\n");
		wrote(apart, "notes.md", "mine\n");
		wrote(outside, "held.txt", "theirs\n");
		hand.before = {
			ends: "/labs/held.txt",
			does: () => {
				renameSync(join(apart, "labs"), join(apart, "labs-moved"));
				linked(apart, "labs", outside);
			},
		};

		const said = await packScratch({
			scratch,
			into,
			name: NAME,
			taken: [],
			apart,
		});

		expect(hand.before).toBeUndefined();
		expect(heldIn(join(into, NAME))).toEqual({
			labs: "/",
			"notes.md": "mine\n",
		});
		expect(said).toMatchObject({
			files: 1,
			stayed: [
				{
					path: `${apart}/labs/held.txt`,
					why: "not where the walk found it",
				},
			],
		});
	});
});
