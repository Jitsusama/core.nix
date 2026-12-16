/**
 * The folder a carry's parts lie in, `bulk` right in a scratch
 * (lib/internal/carry/scratch-goes.ts): it is the harness's own, so
 * no carry packs it or names it, and no archive lays into it.
 */

import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { layScratch } from "../../../../lib/internal/carry/scratch-laid.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { folder, removeAll } from "./support/machines.ts";
import { archiveOf, heldIn, wrote } from "./support/scratch-archive.ts";

const SESSION = "0199aaaa-0000-7000-8000-00000000000b";
const NAME = `${SESSION}.scratch.tar`;
const KEPT = "a name the harness keeps";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A quest's scratch, and the folder its archive is written in. */
function places(): { readonly scratch: string; readonly into: string } {
	const at = folder(made, "bulk");
	const scratch = join(at, "QEST-20261216-BULKED");
	mkdirSync(scratch);
	const into = join(at, "staging");
	mkdirSync(into);
	return { scratch, into };
}

describe("the folder a carry's parts lie in, right in a scratch", () => {
	it("is neither packed nor named by a carry", async () => {
		const at = places();
		wrote(at.scratch, "bulk/skiff/one.scratch.1.tar", "a part\n");
		wrote(at.scratch, "labs/bulk/notes.md", "deeper, a session's\n");
		wrote(at.scratch, "notes.md");

		expect(
			await packScratch({ ...at, name: NAME, taken: [] }),
		).toEqual({ file: NAME, files: 2, bytes: 22, stayed: [], stayedNeeded: 0 });
		expect(Object.keys(heldIn(join(at.into, NAME)))).toEqual([
			"labs",
			"labs/bulk",
			"labs/bulk/notes.md",
			"notes.md",
		]);
	});

	it("stays, named and needed, where a plain file has its name", async () => {
		const at = places();
		wrote(at.scratch, "bulk", "a session's own\n");

		expect(
			await packScratch({ ...at, name: NAME, taken: [] }),
		).toMatchObject({
			files: 0,
			stayed: [{ path: "bulk", why: KEPT, needed: true }],
			stayedNeeded: 1,
		});
	});

	it("is laid into by no archive, in whatever case it is named", () => {
		for (const name of ["bulk", "Bulk"]) {
			const at = places();
			const archive = archiveOf(join(at.into, NAME), [
				{ path: `${name}/`, type: "5" },
				{ path: `${name}/skiff.tar`, holds: "a part\n" },
			]);

			expect(
				layScratch({ archive, scratch: at.scratch, now: Date.now() }),
			).toMatchObject({
				laid: false,
				files: 0,
				stayed: [
					{
						path: NAME,
						why: `entry 1 of the archive "${name}/" can't be laid (${KEPT}), so nothing after it was read`,
					},
				],
			});
		}
	});
});
