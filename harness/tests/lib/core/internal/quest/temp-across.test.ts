/**
 * What a hypha's scratch `tmp/` still holds, brought across to its
 * temporary folder apart: on 17 December a session begun again after
 * its `TMPDIR` came to lie apart met it empty, some forty scripts and
 * two days' counts left behind in its scratch.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { bringTempAcross } from "../../../../../lib/core/internal/quest/temp-across.ts";

let dir: string;
let from: string;
let to: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "temp-across-"));
	from = join(dir, "scratch", "tmp");
	to = join(dir, "quest-temp", "apart");
	mkdirSync(from, { recursive: true });
	mkdirSync(to, { recursive: true });
});

afterEach(() => rmSync(dir, { recursive: true, force: true }));

describe("a scratch's tmp/ brought across to the folder apart", () => {
	it("moves each file and folder it holds, whole", () => {
		writeFileSync(join(from, "watch-heads.sh"), "echo heads\n");
		mkdirSync(join(from, "counts"));
		writeFileSync(join(from, "counts", "day-1"), "41\n");

		expect([...bringTempAcross(from, to)].sort()).toEqual([
			"counts",
			"watch-heads.sh",
		]);

		expect(readFileSync(join(to, "watch-heads.sh"), "utf8")).toBe(
			"echo heads\n",
		);
		expect(readFileSync(join(to, "counts", "day-1"), "utf8")).toBe("41\n");
		expect(readdirSync(from)).toEqual([]);
	});

	it("leaves a link where it is, as the compiled cache's is", () => {
		symlinkSync("/somewhere/jiti", join(from, "jiti"));

		expect(bringTempAcross(from, to)).toEqual([]);

		expect(readlinkSync(join(from, "jiti"))).toBe("/somewhere/jiti");
		expect(existsSync(join(to, "jiti"))).toBe(false);
	});

	it("leaves a name that stands in the folder apart already, both kept", () => {
		writeFileSync(join(from, "watch-heads.sh"), "the older\n");
		writeFileSync(join(to, "watch-heads.sh"), "made since\n");

		expect(bringTempAcross(from, to)).toEqual([]);

		expect(readFileSync(join(to, "watch-heads.sh"), "utf8")).toBe(
			"made since\n",
		);
		expect(readFileSync(join(from, "watch-heads.sh"), "utf8")).toBe(
			"the older\n",
		);
	});

	it("moves nothing where no tmp/ was made, or no folder apart stands", () => {
		expect(bringTempAcross(join(dir, "none"), to), "no tmp/").toEqual([]);

		writeFileSync(join(from, "now"), "1\n");
		expect(bringTempAcross(from, join(dir, "gone")), "no folder").toEqual([]);
		expect(readFileSync(join(from, "now"), "utf8"), "unlost").toBe("1\n");
	});
});
