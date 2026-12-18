import {
	chmodSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	statSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	clearSoFar,
	dropSoFar,
	FOLLOWED_FOR_MS,
	followedUntil,
	layMark,
	liftMark,
	markOf,
	readSoFar,
	SO_FAR_MOST_BYTES,
	soFarFile,
	soFarOf,
	writeSoFar,
} from "../../../../lib/internal/logs/so-far.ts";

let folder: string;
let log: string;

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "so-far-"));
	log = join(folder, "2026-12-09T10-00-00-000Z_s1.jsonl");
	writeFileSync(log, "{}\n", { mode: 0o640 });
	chmodSync(log, 0o640);
});

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

/** A model's message as pi hands it while it is written. */
const message = (content: unknown[]) => ({ role: "assistant", content });

describe("what a message says so far", () => {
	it("joins its text parts as they will read once landed, byte for byte", () => {
		const soFar = soFarOf(
			message([
				{ type: "text", text: "  First line\n" },
				{ type: "toolCall", id: "c1", name: "bash", arguments: { a: 1 } },
				{ type: "text", text: "second  " },
			]),
		);

		expect(soFar).toEqual({ text: "  First line\nsecond  ", tool: "bash" });
	});

	it("says what the model thought in its own words, and never a withheld thought", () => {
		const soFar = soFarOf(
			message([
				{ type: "thinking", thinking: "Weigh it. " },
				{ type: "thinking", thinking: "sealed", redacted: true },
				{ type: "thinking", thinking: "Then act." },
			]),
		);

		expect(soFar).toEqual({ text: "", thinking: "Weigh it. Then act." });
	});

	it("names the newest tool called, and none of what it was called with", () => {
		const soFar = soFarOf(
			message([
				{ type: "toolCall", id: "c1", name: "read", arguments: { p: "/x" } },
				{ type: "toolCall", id: "c2", name: "edit", arguments: { p: "/y" } },
			]),
		);

		expect(soFar).toEqual({ text: "", tool: "edit" });
	});

	it("is nothing of a message with no words, thought or call yet, or of no model's", () => {
		expect(soFarOf(message([]))).toBeUndefined();
		expect(soFarOf(message([{ type: "text", text: "" }]))).toBeUndefined();
		expect(
			soFarOf({ role: "user", content: [{ type: "text", text: "Hi" }] }),
		).toBeUndefined();
		expect(soFarOf("words")).toBeUndefined();
	});

	it("keeps the newest of a text past its bound, cut on a whole character, and says it was cut", () => {
		const long = `${"a".repeat(SO_FAR_MOST_BYTES)}é${"b".repeat(SO_FAR_MOST_BYTES - 1)}`;

		const soFar = soFarOf(message([{ type: "text", text: long }]));

		// The bound falls inside the two bytes of é, which is dropped whole.
		expect(soFar?.text).toBe("b".repeat(SO_FAR_MOST_BYTES - 1));
		expect(soFar).toMatchObject({ cut: true });
		const thought = soFarOf(message([{ type: "thinking", thinking: long }]));
		expect(thought?.thinking).toBe("b".repeat(SO_FAR_MOST_BYTES - 1));
		expect(thought).toMatchObject({ cut: true });
	});
});

describe("the file a message so far is kept in", () => {
	it("lies beside the log, is written whole by a rename, and reads back as written", () => {
		const soFar = {
			at: "2026-12-09T10:00:05.000Z",
			text: "It r",
			tool: "bash",
		};

		writeSoFar(log, soFar);

		expect(soFarFile(log)).toBe(
			join(folder, "2026-12-09T10-00-00-000Z_s1.so-far.json"),
		);
		expect(readSoFar(log)?.soFar).toEqual(soFar);
		expect(readdirSync(folder).sort()).toEqual([
			"2026-12-09T10-00-00-000Z_s1.jsonl",
			"2026-12-09T10-00-00-000Z_s1.so-far.json",
		]);
	});

	it("has the log's own mode, whatever the mask", () => {
		const mask = process.umask(0o077);
		try {
			writeSoFar(log, { at: "2026-12-09T10:00:05.000Z", text: "It r" });
		} finally {
			process.umask(mask);
		}

		expect(statSync(soFarFile(log)).mode & 0o777).toBe(0o640);
	});

	it("reads only what a file of that shape holds, and nothing else it names", () => {
		writeFileSync(
			soFarFile(log),
			JSON.stringify({
				at: "2026-12-09T10:00:05.000Z",
				text: "It r",
				thinking: 7,
				tool: "bash",
				cut: "yes",
				secret: "kept",
			}),
		);

		expect(readSoFar(log)?.soFar).toEqual({
			at: "2026-12-09T10:00:05.000Z",
			text: "It r",
			tool: "bash",
		});
	});

	it("reads nothing of a file that is no such JSON, runs past what one may hold, or is a link", () => {
		writeFileSync(soFarFile(log), "{");
		expect(readSoFar(log)).toBeUndefined();
		writeFileSync(soFarFile(log), JSON.stringify({ at: "x", text: 1 }));
		expect(readSoFar(log)).toBeUndefined();
		writeFileSync(
			soFarFile(log),
			JSON.stringify({ at: "x", text: "a".repeat(17 * SO_FAR_MOST_BYTES) }),
		);
		expect(readSoFar(log)).toBeUndefined();
		rmSync(soFarFile(log));
		const other = join(folder, "other.json");
		writeFileSync(other, JSON.stringify({ at: "x", text: "another's" }));
		symlinkSync(other, soFarFile(log));
		expect(readSoFar(log)).toBeUndefined();
	});

	it("is taken away, and is nothing to read after", () => {
		writeSoFar(log, { at: "2026-12-09T10:00:05.000Z", text: "It r" });

		dropSoFar(log);
		dropSoFar(log);

		expect(readdirSync(folder)).toEqual(["2026-12-09T10-00-00-000Z_s1.jsonl"]);
		expect(readSoFar(log)).toBeUndefined();
	});

	it("writes over a link put where it lies, never through it", () => {
		const other = join(folder, "other.json");
		writeFileSync(other, "theirs");
		symlinkSync(other, soFarFile(log));

		writeSoFar(log, { at: "2026-12-09T10:00:05.000Z", text: "It r" });

		expect(readFileSync(other, "utf8")).toBe("theirs");
		expect(readSoFar(log)?.soFar.text).toBe("It r");
	});
});

describe("the mark a follower lays", () => {
	it("says a reader follows until its time runs out, and no longer once lifted", () => {
		const at = Date.parse("2026-12-09T10:00:00.000Z");

		expect(followedUntil(log)).toBeUndefined();
		expect(layMark(log, at), "the mark is laid").toBe(true);
		expect(followedUntil(log)).toBe(at + FOLLOWED_FOR_MS);
		expect(layMark(log, at + 5_000), "the mark is laid again").toBe(true);
		expect(followedUntil(log)).toBe(at + 5_000 + FOLLOWED_FOR_MS);
		expect(readFileSync(markOf(log), "utf8")).toBe("");

		liftMark(log);

		expect(followedUntil(log)).toBeUndefined();
	});

	it("is not laid through a link, which says nothing follows", () => {
		const other = join(folder, "other");
		writeFileSync(other, "theirs");
		utimesSync(other, 1, 1);
		symlinkSync(other, markOf(log));

		layMark(log, Date.parse("2026-12-09T10:00:00.000Z"));

		expect(statSync(other).mtimeMs).toBe(1000);
		expect(followedUntil(log)).toBeUndefined();
	});

	it("is not laid where its folder can't be written", () => {
		expect(
			layMark(join(folder, "none", "s2.jsonl"), Date.now()),
			"no mark is laid",
		).toBe(false);
	});
});

describe("what a session's start clears", () => {
	it("takes a file an earlier run left, and a mark whose time ran out", () => {
		const at = Date.parse("2026-12-09T10:00:00.000Z");
		writeSoFar(log, { at: "2026-12-09T10:00:05.000Z", text: "It r" });
		layMark(log, at);

		clearSoFar(log, at + FOLLOWED_FOR_MS);

		expect(readdirSync(folder)).toEqual(["2026-12-09T10-00-00-000Z_s1.jsonl"]);
	});

	it("leaves a mark that still says a reader follows", () => {
		const at = Date.parse("2026-12-09T10:00:00.000Z");
		layMark(log, at);

		clearSoFar(log, at + FOLLOWED_FOR_MS - 1);

		expect(followedUntil(log)).toBe(at + FOLLOWED_FOR_MS);
	});
});
