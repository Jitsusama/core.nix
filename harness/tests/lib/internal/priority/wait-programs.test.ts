import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	LARGEST_PROGRAM_BYTES,
	programBytes,
	readWaitPrograms,
	waitProgramHere,
} from "../../../../lib/internal/priority/wait-programs.ts";

const TEXT = "until [ -s ended ]; do sleep 5; done\n";
const SUM = createHash("sha256").update(TEXT).digest("hex");
const WAITS = "/srv/runs/wait.sh";

/** A config whose `waits` section is `section`. */
function configOf(section: unknown): () => ConfigLoadResult {
	return () => ({
		ok: true,
		path: "/etc/config.json",
		config: { version: 1, sections: { waits: section } },
	});
}

/** The files of a machine, by path. */
function filesOf(files: Record<string, string>): (path: string) => Uint8Array {
	return (path) => {
		const text = files[path];
		if (text === undefined) throw new Error(`no file at ${path}`);
		return new TextEncoder().encode(text);
	};
}

describe("the programs a setting names as only waiting", () => {
	it("reads each with its path and its sum", () => {
		expect(
			readWaitPrograms({ programs: [{ path: WAITS, sha256: SUM }] }),
		).toEqual([{ path: WAITS, sha256: SUM }]);
	});

	it("names none where the section is absent or no list", () => {
		expect(readWaitPrograms(undefined)).toEqual([]);
		expect(readWaitPrograms({})).toEqual([]);
		expect(readWaitPrograms({ programs: WAITS })).toEqual([]);
		expect(readWaitPrograms([{ path: WAITS, sha256: SUM }])).toEqual([]);
	});

	it.each([
		["no sum", { path: WAITS }],
		["a sum cut short", { path: WAITS, sha256: SUM.slice(1) }],
		["a sum in capitals", { path: WAITS, sha256: SUM.toUpperCase() }],
		["a path from here", { path: "runs/wait.sh", sha256: SUM }],
		["a path with a space", { path: "/srv/my runs/wait.sh", sha256: SUM }],
		["a path that expands", { path: "/srv/$HOME/wait.sh", sha256: SUM }],
		["a path that is no word", { path: 7, sha256: SUM }],
		["no record", WAITS],
	])("leaves out one with %s, and keeps the rest", (_what, wrong) => {
		expect(
			readWaitPrograms({ programs: [wrong, { path: WAITS, sha256: SUM }] }),
		).toEqual([{ path: WAITS, sha256: SUM }]);
	});
});

describe("a program that only waits on this machine", () => {
	const setting = configOf({ programs: [{ path: WAITS, sha256: SUM }] });

	it("gives the text of one whose file here has the sum the setting names", () => {
		expect(waitProgramHere(WAITS, setting, filesOf({ [WAITS]: TEXT }))).toBe(
			TEXT,
		);
	});

	// What is run is what this gives back: a second opening would read
	// whatever was laid there since the sum.
	it("opens its file once, and gives the text it summed", () => {
		const opened: string[] = [];
		const once = (path: string) => {
			opened.push(path);
			return new TextEncoder().encode(
				opened.length === 1 ? TEXT : "rm -rf out\n",
			);
		};

		expect(waitProgramHere(WAITS, setting, once)).toBe(TEXT);
		expect(opened).toEqual([WAITS]);
	});

	it("reads only the program asked for, whatever else the setting names", () => {
		const opened: string[] = [];
		const both = configOf({
			programs: [
				{ path: "/srv/runs/other.sh", sha256: SUM },
				{ path: WAITS, sha256: SUM },
			],
		});

		waitProgramHere(WAITS, both, (path) => {
			opened.push(path);
			return new TextEncoder().encode(TEXT);
		});

		expect(opened).toEqual([WAITS]);
	});

	it("gives none for a path the setting does not name, and opens nothing", () => {
		const opened: string[] = [];

		expect(
			waitProgramHere("/srv/runs/other.sh", setting, (path) => {
				opened.push(path);
				return new TextEncoder().encode(TEXT);
			}),
		).toBeUndefined();
		expect(opened).toEqual([]);
	});

	it("gives none whose text here is another", () => {
		expect(
			waitProgramHere(
				WAITS,
				setting,
				filesOf({ [WAITS]: `${TEXT}rm -rf out\n` }),
			),
		).toBeUndefined();
	});

	it("gives none this machine has no file of", () => {
		expect(waitProgramHere(WAITS, setting, filesOf({}))).toBeUndefined();
	});

	// Bash is handed the text as one word, which ends at a NUL and is
	// read as UTF-8: bytes that are neither would run as another text.
	it.each([
		["a NUL in it", new Uint8Array([0x64, 0x61, 0x74, 0x65, 0x00, 0x0a])],
		["bytes that are no text", new Uint8Array([0x64, 0xff, 0xfe, 0x0a])],
	])(
		"gives none whose file has %s, though its sum is the one named",
		(_what, bytes) => {
			const sum = createHash("sha256").update(bytes).digest("hex");

			expect(
				waitProgramHere(
					WAITS,
					configOf({ programs: [{ path: WAITS, sha256: sum }] }),
					() => bytes,
				),
			).toBeUndefined();
		},
	);

	it("gives none where the config can't be read", () => {
		const unread = (): ConfigLoadResult => ({
			ok: false,
			path: "/etc/config.json",
			how: "read",
			error: "no such file",
		});

		expect(
			waitProgramHere(WAITS, unread, filesOf({ [WAITS]: TEXT })),
		).toBeUndefined();
	});

	it("gives none where the setting names none, which is how it starts", () => {
		expect(
			waitProgramHere(WAITS, configOf(undefined), filesOf({ [WAITS]: TEXT })),
		).toBeUndefined();
	});
});

describe("the bytes read as a program", () => {
	let root: string;

	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "wait-program-bytes-"));
	});

	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});

	it("are a plain file's, whole", () => {
		const path = join(root, "wait.sh");
		writeFileSync(path, TEXT);

		expect(new TextDecoder().decode(programBytes(path))).toBe(TEXT);
	});

	it("are a file's of the most a program may be, and none of one a byte past it", () => {
		const most = join(root, "most.sh");
		const past = join(root, "past.sh");
		writeFileSync(most, "#".repeat(LARGEST_PROGRAM_BYTES));
		writeFileSync(past, "#".repeat(LARGEST_PROGRAM_BYTES + 1));

		expect(programBytes(most)).toHaveLength(LARGEST_PROGRAM_BYTES);
		expect(() => programBytes(past)).toThrow(/larger than a program's text/);
	});

	// A pipe opened to read waits for its writer, and read to its end
	// waits for as long as the writer likes: on the harness's own thread.
	it("are none of a pipe laid where a program goes, and nothing waits on it", () => {
		const pipe = join(root, "pipe.sh");
		execFileSync("mkfifo", [pipe]);

		expect(() => programBytes(pipe)).toThrow(/is no program's text/);
	});

	it("are none of a folder", () => {
		const folder = join(root, "wait.sh");
		mkdirSync(folder);

		expect(() => programBytes(folder)).toThrow(/is no program's text/);
	});
});
