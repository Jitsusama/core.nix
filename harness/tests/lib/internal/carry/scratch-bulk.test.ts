/**
 * The folder `bulk` right in a scratch, which the harness keeps for
 * the parts of a scratch too large for one archive
 * (lib/internal/carry/scratch-bulk.ts): nothing under it goes, and
 * where it holds anything but such parts it is named as staying, so
 * a session's own folder of that name is never left without a word.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { keepStands } from "../../../../lib/internal/carry/scratch-ahead-laid.ts";
import { packScratch } from "../../../../lib/internal/carry/scratch-packed.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	heldIn,
	linked,
	type Places,
	placesIn,
	wrote,
} from "./support/scratch-archive.ts";

const NAME = "bulky.scratch.tar";

/** Why a `bulk` folder holding more than parts is named. */
const OTHERS = "a name the harness keeps, holding other than a carry's parts";

const made: string[] = [];
afterEach(() => removeAll(made));

const places = (): Places =>
	placesIn(folder(made, "bulky"), "QEST-20261216-BULKYS");

const packed = (at: Places) => packScratch({ ...at, name: NAME, taken: [] });

describe("the folder a scratch's parts are kept in, right in a scratch", () => {
	it("is passed over without a word where it holds only a carry's parts", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "read\n");
		wrote(at.scratch, "bulk/kestrel/0199aaaa.scratch.1.tar", "a part\n");
		wrote(at.scratch, "bulk/kestrel/0199aaaa.scratch.2.tar.partial", "half\n");
		wrote(at.scratch, "bulk/osprey/0199bbbb.scratch.12.tar", "another's\n");

		expect(await packed(at)).toMatchObject({ files: 1, stayed: [] });
		expect(heldIn(join(at.into, NAME))).toEqual({ "notes.md": "read\n" });
	});

	it("is passed over where it holds the parts of a pass sent ahead, and the folder this machine laid one in", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "read\n");
		wrote(at.scratch, "bulk/kestrel/0199aaaa.ahead.3.1.tar", "a part\n");
		wrote(at.scratch, "bulk/kestrel/0199aaaa.ahead.3.2.tar.partial", "half\n");
		wrote(at.scratch, "bulk/osprey/0199bbbb.ahead/labs/a.bin", "laid\n");
		const laid = { scratch: at.scratch, from: "osprey", session: "0199bbbb" };
		keepStands(laid, { pass: 1, whole: true });

		expect(await packed(at)).toMatchObject({ files: 1, stayed: [] });
		expect(heldIn(join(at.into, NAME))).toEqual({ "notes.md": "read\n" });
	});

	it("is named where it holds a folder named as one passes are laid in that this machine laid none in", async () => {
		const at = places();
		wrote(at.scratch, "notes.md", "read\n");
		wrote(at.scratch, "bulk/osprey/0199bbbb.ahead/labs/a.bin", "its own\n");

		expect(await packed(at)).toMatchObject({
			files: 1,
			stayed: [{ path: "bulk/", why: OTHERS, needed: true }],
		});
	});

	it.each([
		[
			"a pass's part numbered from nothing",
			"bulk/kestrel/0199aaaa.ahead.0.1.tar",
		],
		[
			"a file named as the folder a pass is laid in",
			"bulk/kestrel/0199aaaa.ahead",
		],
		["a file right in it", "bulk/measured.csv"],
		["a file beside a machine's parts", "bulk/kestrel/notes.md"],
		["a folder beside a machine's parts", "bulk/kestrel/runs/1.log"],
		["a part numbered from nothing", "bulk/kestrel/0199aaaa.scratch.0.tar"],
	])("is named as staying, and needed, where it holds %s", async (_, path) => {
		const at = places();
		wrote(at.scratch, "bulk/kestrel/0199aaaa.scratch.1.tar", "a part\n");
		wrote(at.scratch, path, "a session's own\n");

		expect(await packed(at)).toMatchObject({
			files: 0,
			stayed: [{ path: "bulk/", why: OTHERS, needed: true }],
			stayedNeeded: 1,
		});
	});

	it("is named where a machine's folder in it is a link", async () => {
		const at = places();
		const elsewhere = folder(made, "elsewhere");
		wrote(at.scratch, "bulk/kestrel/0199aaaa.scratch.1.tar", "a part\n");
		linked(join(at.scratch, "bulk"), "osprey", elsewhere);

		const said = await packed(at);

		// Not weighed: the parts in it are the harness's, and no session's.
		expect(said?.stayed).toEqual([
			{ path: "bulk/", why: OTHERS, needed: true },
		]);
		expect(said).toHaveProperty("stayedNeededUnweighed", 1);
		expect(said).not.toHaveProperty("stayedNeededBytes");
	});
});
