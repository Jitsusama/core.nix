/**
 * The attachments of a hypha this machine keeps, read from its folder:
 * the list of them, and one of them as text or as what it is instead.
 */

import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	attachedHere,
	attachmentHere,
	LOOKED_MOST,
	READ_MOST,
} from "../../../../../lib/internal/quest/documents/attached-here.ts";

let hypha = "";
let attachments = "";
beforeEach(() => {
	hypha = mkdtempSync(join(tmpdir(), "attached-here-"));
	attachments = join(hypha, "attachments");
	mkdirSync(attachments);
});
afterEach(() => {
	rmSync(hypha, { recursive: true, force: true });
});

describe("the list of what a hypha kept here attaches", () => {
	it("names each file at any depth by its path from the hypha's folder, in order, with its size", () => {
		mkdirSync(join(attachments, "lanes", "first"), { recursive: true });
		writeFileSync(join(attachments, "notes.md"), "four");
		writeFileSync(join(attachments, "chart.md"), "seven77");
		writeFileSync(join(attachments, "lanes", "first", "capture.json"), "{}");

		expect(attachedHere(hypha)).toEqual({
			files: [
				{ name: "attachments/chart.md", bytes: 7 },
				{ name: "attachments/lanes/first/capture.json", bytes: 2 },
				{ name: "attachments/notes.md", bytes: 4 },
			],
			unnamed: 0,
			past: false,
		});
	});

	it("lists none for a hypha with no such folder", () => {
		rmSync(attachments, { recursive: true });

		expect(attachedHere(hypha)).toEqual({
			files: [],
			unnamed: 0,
			past: false,
		});
	});

	it("follows no link, and counts apart a file whose name is no plain path", () => {
		const outside = mkdtempSync(join(tmpdir(), "attached-outside-"));
		writeFileSync(join(outside, "outside.md"), "elsewhere");
		symlinkSync(outside, join(attachments, "linked"));
		symlinkSync(join(outside, "outside.md"), join(attachments, "link.md"));
		writeFileSync(join(attachments, "two words.md"), "x");

		const listed = attachedHere(hypha);
		rmSync(outside, { recursive: true, force: true });

		expect(listed).toEqual({ files: [], unnamed: 1, past: false });
	});

	it("looks at no more entries than a node does, and says more lie past them", () => {
		for (let n = 0; n <= LOOKED_MOST; n += 1) {
			writeFileSync(join(attachments, `f${n}.md`), "");
		}

		const listed = attachedHere(hypha);

		expect({ named: listed.files.length, past: listed.past }).toEqual({
			named: LOOKED_MOST,
			past: true,
		});
	});
});

describe("one attachment of a hypha kept here", () => {
	it("is its text", () => {
		writeFileSync(join(attachments, "chart.md"), "Trois barres: é.\n");

		expect(attachmentHere(hypha, "attachments/chart.md")).toEqual({
			text: "Trois barres: é.\n",
		});
	});

	it("is none where no file is there, or a folder is", () => {
		mkdirSync(join(attachments, "runs"));

		expect(attachmentHere(hypha, "attachments/absent.md")).toEqual({
			none: true,
		});
		expect(attachmentHere(hypha, "attachments/runs")).toEqual({ none: true });
	});

	it("is none where a link stands in its path", () => {
		const outside = mkdtempSync(join(tmpdir(), "attached-outside-"));
		writeFileSync(join(outside, "outside.md"), "elsewhere");
		symlinkSync(outside, join(attachments, "linked"));
		symlinkSync(join(outside, "outside.md"), join(attachments, "link.md"));

		const through = attachmentHere(hypha, "attachments/linked/outside.md");
		const link = attachmentHere(hypha, "attachments/link.md");
		rmSync(outside, { recursive: true, force: true });

		expect([through, link]).toEqual([{ none: true }, { none: true }]);
	});

	it.each([
		["holds a nought byte", Buffer.from([0x50, 0, 0x4b])],
		["is no UTF-8", Buffer.from([0xc3, 0x28])],
	])("is not said where it %s", (_, bytes) => {
		writeFileSync(join(attachments, "shot.bin"), bytes);

		expect(attachmentHere(hypha, "attachments/shot.bin")).toEqual({
			unsaid: "not text",
			bytes: bytes.length,
		});
	});

	it("is not said where it is longer than is read at once", () => {
		writeFileSync(join(attachments, "trace.md"), "x".repeat(READ_MOST + 1));

		expect(attachmentHere(hypha, "attachments/trace.md")).toEqual({
			unsaid: "long",
			bytes: READ_MOST + 1,
		});
	});
});
