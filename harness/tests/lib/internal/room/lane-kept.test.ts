/**
 * A lane's capture as a hypha's record keeps it: every file as text in
 * parts an attachment may be, which joined and decoded are the file
 * again, so the record still seals and its backup holds nothing back.
 */

import { createHash } from "node:crypto";
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	statSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ATTACHMENT_LIMITS } from "../../../../lib/core/internal/quest/record.ts";
import { auditQuestRecord } from "../../../../lib/core/internal/quest/record-audit.ts";
import {
	CAPTURE_NOTE,
	type LaneCapture,
} from "../../../../lib/internal/room/lane-capture.ts";
import {
	type KeptNote,
	keepInRecord,
} from "../../../../lib/internal/room/lane-kept.ts";

const made: string[] = [];

afterEach(() => {
	for (const path of made.splice(0)) {
		rmSync(path, { recursive: true, force: true });
	}
});

/** Whether anything lies at `path`, said so a failed expect names which. */
const lies = (path: string) => (existsSync(path) ? "there" : "gone");

const LANE = "mmpfvf-1217195545-74670931";

const CAPTURE: LaneCapture = {
	folder: `/room/trees/${LANE}`,
	session: "01a28593-3178-728d-8d7b-8dfb74670931",
	at: "2026-12-17T20:00:00.000Z",
	files: ["notes.md"],
	clones: [],
	passed: [],
	back: ["Copy what lies under files/ into a folder."],
};

/** A hypha's record and a capture as it was written, with nothing kept yet. */
function captured(): { record: string; raw: string; into: string } {
	const root = mkdtempSync(join(tmpdir(), "lane-kept-"));
	made.push(root);
	const record = join(root, "quests", "QEST-20261217-MMPFVF");
	const raw = join(root, "raw");
	mkdirSync(join(raw, "files"), { recursive: true });
	mkdirSync(record, { recursive: true });
	writeFileSync(join(record, "README.md"), "# A Hypha\n");
	writeFileSync(join(raw, "files", "notes.md"), "only here\n");
	writeFileSync(join(raw, CAPTURE_NOTE), "{}\n");
	return { record, raw, into: join(record, "attachments", "lanes", LANE) };
}

/** The note a kept capture lies beside. */
const noteOf = (into: string): KeptNote =>
	JSON.parse(readFileSync(join(into, CAPTURE_NOTE), "utf8"));

/** A kept file as its parts, joined and decoded, give it back. */
function backFrom(into: string, file: string): Buffer {
	const kept = noteOf(into).kept.find((one) => one.file === file);
	const read = Buffer.concat(
		(kept?.parts ?? []).map((part) => readFileSync(join(into, part))),
	);
	return kept?.as === "text" ? read : Buffer.from(String(read), "base64");
}

describe("a lane's capture kept in its hypha's record", () => {
	it("is its text as it was, for a scan of the record to read, named in a note with how it comes back", () => {
		const { raw, into } = captured();

		const kept = keepInRecord(CAPTURE, raw, into, 1024 * 1024);

		expect(kept).toEqual({ ok: true });
		expect(readFileSync(join(into, "0001.txt"), "utf8")).toBe("only here\n");
		const note = noteOf(into);
		expect(note).toMatchObject({ folder: CAPTURE.folder, files: ["notes.md"] });
		expect(note.kept).toEqual([
			{
				file: "files/notes.md",
				bytes: 10,
				sha256: createHash("sha256").update("only here\n").digest("hex"),
				as: "text",
				parts: ["0001.txt"],
			},
		]);
		expect(note.back[0]).toContain("base64 -d");
		expect(note.back.slice(1)).toEqual(CAPTURE.back);
	});

	it("cuts a bundle past what an attachment may be into parts that join to it, and the record still seals", () => {
		const { record, raw, into } = captured();
		const bundle = Buffer.alloc(2 * 1024 * 1024 + 7);
		for (let at = 0; at < bundle.length; at += 1) bundle[at] = (at * 31) % 256;
		writeFileSync(join(raw, "clone-1.bundle"), bundle);

		const kept = keepInRecord(CAPTURE, raw, into, 8 * 1024 * 1024);

		expect(kept).toEqual({ ok: true });
		expect(
			backFrom(into, "clone-1.bundle").equals(bundle),
			"decodes whole",
		).toBe(true);
		expect(noteOf(into).kept.map((one) => [one.file, one.as])).toEqual([
			["clone-1.bundle", "base64"],
			["files/notes.md", "text"],
		]);
		const sizes = readdirSync(into).map(
			(name) => statSync(join(into, name)).size,
		);
		expect(Math.max(...sizes)).toBeLessThanOrEqual(ATTACHMENT_LIMITS.textBytes);
		const audit = auditQuestRecord(record);
		expect(audit.attachments).toEqual([]);
		expect(audit.uncited).toEqual([]);
		expect(audit.strays).toEqual([]);
	});

	it("keeps a link as where it led, and an empty file as one empty text", () => {
		const { raw, into } = captured();
		symlinkSync("../elsewhere", join(raw, "files", "there"));
		writeFileSync(join(raw, "files", "empty"), "");

		expect(keepInRecord(CAPTURE, raw, into, 1024)).toEqual({ ok: true });

		const note = noteOf(into);
		expect(note.links).toEqual([{ file: "files/there", to: "../elsewhere" }]);
		expect(note.kept.map((one) => [one.file, one.bytes])).toEqual([
			["files/empty", 0],
			["files/notes.md", 10],
		]);
		expect(backFrom(into, "files/empty")).toHaveLength(0);
	});

	it("keeps nothing of a capture past what a record keeps of one folder, and says so", () => {
		const { raw, into } = captured();

		const kept = keepInRecord(CAPTURE, raw, into, 9);

		expect(kept).toMatchObject({ ok: false });
		expect(kept).toHaveProperty(
			"why",
			expect.stringContaining("more than 9 bytes"),
		);
		expect(lies(into)).toBe("gone");
	});

	it("writes over nothing that lies where it would be kept", () => {
		const { raw, into } = captured();
		mkdirSync(into, { recursive: true });
		writeFileSync(join(into, "theirs.md"), "kept before\n");

		expect(keepInRecord(CAPTURE, raw, into, 1024)).toMatchObject({ ok: false });
		expect(readdirSync(into)).toEqual(["theirs.md"]);
	});
});
