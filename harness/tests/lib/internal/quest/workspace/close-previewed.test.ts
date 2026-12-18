/**
 * What a dry run of closing a hypha says of what was read: what would
 * refuse it, then its record, its scratch, its trees and its
 * documents, ending on the sentence that says nothing was done.
 */

import { describe, expect, it } from "vitest";
import {
	type CloseRead,
	closedAlreadySaid,
	closePreviewSaid,
} from "../../../../../lib/internal/quest/workspace/close-previewed.ts";

const ID = "QEST-20261001-AAAAAA";

/** A close read with nothing to refuse it and nothing held. */
const read = (over: Partial<CloseRead> = {}): CloseRead => ({
	action: "conclude",
	id: ID,
	status: "active",
	priority: "driving",
	trees: [],
	documents: [],
	more: [],
	...over,
});

/** The lines a dry run says. */
const lines = (over: Partial<CloseRead> = {}) =>
	closePreviewSaid(read(over)).split("\n");

describe("closePreviewSaid", () => {
	it("opens on the hypha and the act, and ends by saying nothing was done", () => {
		const said = lines({ title: "Calm Water" });

		expect(said[0]).toBe(
			`Dry run of \`autolyse\` on ${ID} (Calm Water), the hypha this session extends, as it reads now.`,
		);
		expect(said.at(-1)).toBe("This was a dry run: nothing was done.");
	});

	it("says a refusal before what the close would do once nothing refuses it", () => {
		const said = lines({ refusal: "Its record is not whole yet." });

		expect(said[1]).toBe(
			"Run for real with no `reason` it would be refused in these words: Its record is not whole yet.",
		);
		expect(said[2]).toBe(
			"A dry run raises no row for the person; the real call raises one where those words say so.",
		);
		expect(said[3]).toBe("Once nothing refuses it, it would do what follows.");
	});

	it("says a regress's refusal as one of the call as it was made", () => {
		const said = lines({ action: "retire", refusal: "It is held on a row." });

		expect(said[1]).toBe(
			"Run for real it would be refused in these words: It is held on a row.",
		);
	});

	it("says the record's status and growth, and a growth that stays", () => {
		expect(lines()).toContain(
			"Its record would go from growing to autolysed, and its growth from apical to latent.",
		);
		expect(lines({ action: "retire", priority: "someday" })).toContain(
			"Its record would go from growing to regressed, and its growth would stay latent.",
		);
	});

	it("says folders that would be left standing, and why, after them", () => {
		const said = lines({
			scratch: {
				scratch: { path: "/scratch/it", holds: 1 },
				temp: { path: "/scratch/it/tmp", holds: 0 },
				stays: "Something still works in it.",
			},
		});

		expect(said).toContain(
			"Its scratch folder, /scratch/it, holds 1 entry and would be left standing.",
		);
		expect(said).toContain(
			"Its temporary folder, /scratch/it/tmp, holds nothing and would be left standing.",
		);
		expect(said[said.indexOf("Something still works in it.") - 1]).toContain(
			"temporary folder",
		);
	});

	it("says a temporary folder apart is removed whole where no scratch folder stands", () => {
		const said = lines({
			scratch: {
				scratch: { path: "/scratch/it" },
				temp: { path: "/temp/it", holds: 2 },
			},
		});

		expect(said).toContain(
			"Its temporary folder, /temp/it, holds 2 entries and would be removed whole.",
		);
		expect(said).toContain("No scratch folder stands at /scratch/it.");
	});

	it("says an older scratch directory goes as well", () => {
		expect(lines({ older: "/old/scratch" })).toContain(
			"Its older scratch directory, /old/scratch, would be removed as well.",
		);
	});

	it("says each tree with the work read in it, or its fate alone where none was read", () => {
		const said = lines({
			trees: [
				{ path: "/t/one", work: "it holds uncommitted work", fate: "it goes" },
				{ path: "/t/two", fate: "it would stay" },
			],
		});

		expect(said).toContain("- /t/one: it holds uncommitted work; it goes.");
		expect(said).toContain("- /t/two: it would stay.");
	});

	it("says there is no tree and no document where there is none", () => {
		const said = lines();

		expect(said).toContain(
			"It has no tree on this machine for a close to ask after.",
		);
		expect(said).toContain("It has no document.");
	});

	it("says what else was read, then what a dry run doesn't read", () => {
		const said = lines({ more: ["Its scratch may remain on kestrel."] });

		expect(said.at(-3)).toBe("Its scratch may remain on kestrel.");
		expect(said.at(-2)).toContain("Not read here: what it has waiting on");
	});
});

describe("closedAlreadySaid", () => {
	it("says the hypha is closed already and that nothing was done", () => {
		const said = closedAlreadySaid({ action: "retire", id: ID });

		expect(said).toContain("It is already regressed:");
		expect(said).toMatch(/ This was a dry run: nothing was done\.$/);
	});
});
