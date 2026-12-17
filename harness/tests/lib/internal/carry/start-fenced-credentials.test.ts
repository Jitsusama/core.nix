/**
 * What a carry takes of a fenced read and a fenced pack where they
 * read files never added for a credential: counts, never a name,
 * and a why only by the words a read knows. The runs here are stood
 * in for, as in start-fenced.test.ts, saying whatever a fenced
 * command could make them say; the real ones run in
 * start-fenced-runs.test.ts.
 */

import { afterEach, describe, expect, it } from "vitest";
import {
	fencedRead,
	packedAway,
} from "../../../../lib/internal/carry/start-fenced.ts";
import {
	filesIn,
	PACKED,
	pack,
	saying,
	sideCheckout,
} from "./support/fenced-said.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const checkout = () => sideCheckout(made);

describe("the files never added that a read inside a fence says stay as read for a credential", () => {
	/** A read that says `kept` of a `kind` checkout, by runs told the session began at 5, and that its carry reads for a credential where `reads`. */
	function read(kind: string, kept: unknown, reads = true) {
		const { runs, asked } = saying(
			JSON.stringify({ kind, added: 1, why: "Nothing.", kept }),
		);
		const told = { ...runs, began: 5 };
		return { asked, runs: reads ? { ...told, reads: true as const } : told };
	}

	it("tells the run to read for one, after when the session began, and takes counts, no name, and a why only by the words a read knows", async () => {
		const top = await checkout();
		const said = {
			matched: 1,
			unread: 2,
			why: "said inside",
			codes: ["kind", "now run this"],
			names: ["x"],
		};
		const { runs, asked } = read("brought", said);
		const into = folder(made, "stage");

		expect(await fencedRead(runs, top)).toMatchObject({
			kind: "brought",
			added: 1,
			kept: {
				matched: 1,
				unread: 2,
				why: "gitleaks passes over a file it takes for an archive, a database or another that is no text",
				names: [],
			},
		});
		expect(
			asked[0]?.limits.clockMs,
			"the read's own clock beside the checkout's",
		).toBe(120_000);
		await packedAway(runs, top, into, "app", folder(made, "home"));
		expect(
			asked.map(({ command }) => command.split(" ").slice(-2).join(" ")),
			"the read and the pack alike",
		).toEqual(["'5' 'credentials'", "'5' 'credentials'"]);
	});

	it("tells no run to read where its carry reads none, and takes no count from one", async () => {
		const top = await checkout();
		const { runs, asked } = read("brought", { matched: 1, unread: 0 }, false);

		expect(await fencedRead(runs, top)).not.toHaveProperty("kept");
		expect(asked[0]?.command).toMatch(/ 'reads' '[^']*' '5'$/);
		expect(asked[0]?.limits.clockMs, "the checkout's clock alone").toBe(90_000);
	});

	it("takes none from counts that are no counts, or that count none", async () => {
		const top = await checkout();

		for (const kept of [
			{ matched: 0, unread: 0 },
			{ matched: -1, unread: "many" },
			3,
			undefined,
		]) {
			expect(
				await fencedRead(read("brought", kept).runs, top),
				JSON.stringify(kept),
			).not.toHaveProperty("kept");
		}
	});

	// The pack reads the checkout again, and what its patch holds is
	// by that read: its counts are the ones a done file keeps.
	it("takes from a pack how many files never added went, how many its read kept back and how many were made since, each a count", async () => {
		const top = await checkout();
		const never = {
			count: 3,
			since: 1,
			bytes: 99,
			files: [{ name: "x", bytes: 99 }],
			kept: { matched: 1, unread: 1, codes: ["size"], names: ["y"] },
		};
		const { runs } = saying(pack({ ...PACKED, never }));

		const packed = await packedAway(
			{ ...runs, began: 5, reads: true },
			top,
			folder(made, "stage"),
			"app",
			folder(made, "home"),
		);

		expect(packed).toMatchObject({
			kind: "carried",
			never: {
				count: 3,
				since: 1,
				kept: {
					matched: 1,
					unread: 1,
					why: "a carry reads no file larger than 8.0 MiB for a credential, and no more than 64.0 MiB of them in all",
				},
			},
		});
		expect(
			packed.kind === "carried" ? Object.keys(packed.never ?? {}) : packed,
			"and no name or size of one",
		).toEqual(["count", "kept", "since"]);
	});

	it("takes none from a pack that says no count of them, or counts none", async () => {
		const top = await checkout();

		for (const never of [undefined, 3, { count: "many" }, { count: 0 }]) {
			const packed = await packedAway(
				saying(pack({ ...PACKED, never })).runs,
				top,
				folder(made, "stage"),
				"app",
				folder(made, "home"),
			);

			expect(packed.kind, JSON.stringify(never)).toBe("carried");
			expect(packed, JSON.stringify(never)).not.toHaveProperty("never");
		}
	});

	// The pack's own read may keep back what the read before it let
	// go, as where gitleaks then takes too long: that refuses no carry.
	it("goes as no tree, refusing nothing, where the pack finds nothing in it for a carry to take", async () => {
		const top = await checkout();
		const { runs } = saying('{"kind":"clean","why":"It holds nothing."}\n');
		const into = folder(made, "stage");

		expect(
			await packedAway(runs, top, into, "app", folder(made, "home")),
		).toEqual({
			kind: "skipped",
			path: top,
			why: `It held nothing for a carry to take when its bundle and its patch were made inside this session's fence, so it isn't carried and stays as it is. Its read, run inside this session's fence, said, in words nothing checked: "It holds nothing."`,
		});
		expect(filesIn(into), "nothing kept").toEqual([]);
	});

	it("names the checkout whose only files never added are kept back, for its session to be told", async () => {
		const top = await checkout();
		const kept = { matched: 2, unread: 0, names: [] };

		expect(
			await fencedRead(read("clean", { matched: 2, unread: 0 }).runs, top),
		).toMatchObject({
			kind: "clean",
			left: { folder: top, count: 0, names: [], kept },
		});
	});
});
