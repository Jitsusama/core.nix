import { createHash } from "node:crypto";
import { describe, expect, it } from "vitest";
import type { ConfigLoadResult } from "../../../../lib/internal/config/loader.ts";
import {
	readWaitPrograms,
	waitProgramsHere,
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

describe("the programs that only wait on this machine", () => {
	const setting = configOf({ programs: [{ path: WAITS, sha256: SUM }] });

	it("names one whose text here has the sum the setting names", () => {
		expect(waitProgramsHere(setting, filesOf({ [WAITS]: TEXT }))).toEqual([
			WAITS,
		]);
	});

	it("names none whose text here is another", () => {
		expect(
			waitProgramsHere(setting, filesOf({ [WAITS]: `${TEXT}rm -rf out\n` })),
		).toEqual([]);
	});

	it("names none this machine has no file of", () => {
		expect(waitProgramsHere(setting, filesOf({}))).toEqual([]);
	});

	it("names none where the config can't be read", () => {
		const unread = (): ConfigLoadResult => ({
			ok: false,
			path: "/etc/config.json",
			error: "no such file",
		});

		expect(waitProgramsHere(unread, filesOf({ [WAITS]: TEXT }))).toEqual([]);
	});

	it("names none where the setting names none, which is how it starts", () => {
		expect(
			waitProgramsHere(configOf(undefined), filesOf({ [WAITS]: TEXT })),
		).toEqual([]);
	});
});
