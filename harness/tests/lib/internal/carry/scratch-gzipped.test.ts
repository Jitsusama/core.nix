/**
 * A scratch's archive gzipped to cross, and unzipped where it lands
 * (lib/internal/carry/scratch-gzipped.ts): the file is another
 * machine's word, so a landing counts every bound as it reads and
 * leaves nothing behind where one doesn't hold.
 */

import { randomBytes } from "node:crypto";
import {
	existsSync,
	readFileSync,
	statSync,
	symlinkSync,
	truncateSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { crc32, deflateRawSync, gunzipSync, gzipSync } from "node:zlib";
import { afterEach, describe, expect, it } from "vitest";
import {
	gzipFile,
	gzippedNameOf,
	isGzippedName,
	MEMBER_HOLDS,
	plainNameOf,
	unzipFile,
} from "../../../../lib/internal/carry/scratch-gzipped.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const MIB = 1024 * 1024;

/** Lines of a log, `bytes` of them, which gzip well. */
const lines = (bytes: number): Buffer => {
	const line =
		'{"at":"2026-12-17T16:10:00Z","judged":"refused","by":"osprey"}\n';
	return Buffer.from(line.repeat(Math.ceil(bytes / line.length))).subarray(
		0,
		bytes,
	);
};

/** A folder holding `plain` as a file, and where its gzipped and unzipped forms go. */
const beside = (plain: Buffer) => {
	const dir = folder(made, "gzipped-");
	const from = join(dir, "s.scratch.tar");
	writeFileSync(from, plain);
	return { dir, from, gz: join(dir, "s.scratch.tar.gz"), to: join(dir, "out") };
};

/**
 * A member as a carry writes one, opening as `gz`'s first does: what
 * `holds` deflates to, or `body` in its place, then the sum and the
 * length `holds` has.
 */
const member = (gz: string, holds: Buffer, body = deflateRawSync(holds)) => {
	const head = Buffer.from(readFileSync(gz).subarray(0, 20));
	const tail = Buffer.alloc(8);
	tail.writeUInt32LE(crc32(holds), 0);
	tail.writeUInt32LE(holds.length, 4);
	head.writeUInt32LE(head.length + body.length + tail.length, 16);
	return Buffer.concat([head, body, tail]);
};

describe("a scratch's archive, gzipped to cross", () => {
	it("is named for the archive it holds, and that name read back", () => {
		expect(gzippedNameOf("s.scratch.tar")).toBe("s.scratch.tar.gz");
		expect(plainNameOf("s.scratch.tar.gz")).toBe("s.scratch.tar");
		expect(plainNameOf("s.scratch.tar")).toBe("s.scratch.tar");
		expect(isGzippedName("s.scratch.tar.gz"), "a gzipped name").toBe(true);
		expect(isGzippedName("s.scratch.tar"), "a plain name").toBe(false);
	});

	it("unzips to the bytes it was gzipped from, over more members than one", async () => {
		const plain = lines(3 * MEMBER_HOLDS + 4097);
		const { from, gz, to } = beside(plain);

		const bytes = await gzipFile(from, gz);

		expect(bytes).toBe(statSync(gz).size);
		expect(bytes).toBeLessThan(plain.length / 4);
		expect(unzipFile(gz, to, plain.length)).toBeUndefined();
		expect(readFileSync(to).equals(plain), "the same bytes").toBe(true);
	});

	it("unzips whole where nothing of it gzips smaller, each member within what one may be", async () => {
		const plain = randomBytes(2 * MEMBER_HOLDS + 1);
		const { from, gz, to } = beside(plain);

		const bytes = await gzipFile(from, gz);

		// Three members, each stored at a few hundred bytes' cost.
		expect(bytes).toBeGreaterThan(plain.length);
		expect(bytes).toBeLessThan(plain.length + 3 * 1024);
		expect(unzipFile(gz, to, plain.length)).toBeUndefined();
		expect(readFileSync(to).equals(plain), "the same bytes").toBe(true);
	});

	it("is one gzip stream to any other reader", async () => {
		const plain = lines(MEMBER_HOLDS + 1);
		const { from, gz } = beside(plain);

		await gzipFile(from, gz);

		expect(gunzipSync(readFileSync(gz)).equals(plain), "as gzip reads it").toBe(
			true,
		);
	});

	it("holds no member for a file that holds nothing", async () => {
		const { from, gz, to } = beside(Buffer.alloc(0));

		expect(await gzipFile(from, gz)).toBe(0);
		expect(unzipFile(gz, to, MIB)).toBeUndefined();
		expect(statSync(to).size).toBe(0);
	});

	it("is said damaged, and nothing left, where a member's bytes were changed", async () => {
		const { from, gz, to } = beside(lines(2 * MEMBER_HOLDS));
		await gzipFile(from, gz);
		const bytes = readFileSync(gz);
		// Past the first member's header, inside what it holds.
		bytes[64] = (bytes[64] ?? 0) ^ 0xff;
		writeFileSync(gz, bytes);

		const why = unzipFile(gz, to, 4 * MIB);

		expect(why).toMatch(/^its member at byte 0 doesn't unzip/);
		expect(existsSync(to), "a part of it").toBe(false);
	});

	it.each([
		["the sum it ends on", 8, "another sum"],
		["the length it ends on", 4, "another length"],
	])("is said damaged by %s alone", async (_what, fromEnd, how) => {
		const { from, gz, to } = beside(lines(4096));
		const bytes = await gzipFile(from, gz);
		const file = readFileSync(gz);
		file[bytes - fromEnd] = (file[bytes - fromEnd] ?? 0) ^ 0x01;
		writeFileSync(gz, file);

		expect(unzipFile(gz, to, MIB)).toBe(
			`its member at byte 0 doesn't unzip (${how})`,
		);
		expect(existsSync(to), "a part of it").toBe(false);
	});

	it("is said damaged where bytes follow what a member unzips to", async () => {
		const { from, gz, to } = beside(lines(4096));
		await gzipFile(from, gz);
		const holds = lines(4096);
		const padded = Buffer.concat([deflateRawSync(holds), Buffer.alloc(64)]);
		writeFileSync(gz, member(gz, holds, padded));

		expect(unzipFile(gz, to, MIB)).toBe(
			"its member at byte 0 doesn't unzip (bytes follow what it holds)",
		);
		expect(existsSync(to), "a part of it").toBe(false);
	});

	it.each([
		["longer than a member may be", 0xffffffff],
		["shorter than a member's own ends", 27],
	])("is not read where a member says it is %s", async (_what, length) => {
		const { from, gz, to } = beside(lines(4096));
		await gzipFile(from, gz);
		const file = readFileSync(gz);
		file.writeUInt32LE(length, 16);
		writeFileSync(gz, file);

		expect(unzipFile(gz, to, MIB)).toBe(
			"its member at byte 0 is none a carry gzips",
		);
		expect(existsSync(to), "a part of it").toBe(false);
	});

	it("is unzipped no further than a member may hold, whatever one unzips to", async () => {
		const { from, gz, to } = beside(lines(4096));
		await gzipFile(from, gz);
		writeFileSync(gz, member(gz, Buffer.alloc(2 * MEMBER_HOLDS)));

		expect(unzipFile(gz, to, 4 * MIB)).toMatch(
			/^its member at byte 0 doesn't unzip \(/,
		);
		expect(existsSync(to), "a part of it").toBe(false);
	});

	it("is not walked where its members hold nothing, or less than one holds before the last", async () => {
		const { from, gz, to } = beside(lines(4096));
		await gzipFile(from, gz);
		const none = member(gz, Buffer.alloc(0));
		const short = member(gz, lines(4096));

		writeFileSync(gz, Buffer.concat(Array.from({ length: 300 }, () => none)));
		expect(unzipFile(gz, to, MIB), "members that hold nothing").toBe(
			"its member at byte 0 is none a carry gzips",
		);
		writeFileSync(gz, Buffer.concat([short, short]));
		expect(unzipFile(gz, to, MIB), "a short member before the last").toBe(
			"its member at byte 0 is none a carry gzips",
		);
		expect(existsSync(to), "a part of it").toBe(false);
	});

	it("is said cut short, and nothing left, where it ends inside a member", async () => {
		const { from, gz, to } = beside(lines(2 * MEMBER_HOLDS));
		const bytes = await gzipFile(from, gz);
		truncateSync(gz, bytes - 9);

		const why = unzipFile(gz, to, 4 * MIB);

		expect(why).toMatch(/ends inside a member$/);
		expect(existsSync(to), "a part of it").toBe(false);
	});

	it("is unzipped no further than the most it may hold", async () => {
		const { from, gz, to } = beside(lines(2 * MEMBER_HOLDS));
		await gzipFile(from, gz);

		const why = unzipFile(gz, to, 2 * MEMBER_HOLDS - 1);

		expect(why).toBe(
			`it unzips past the ${2 * MEMBER_HOLDS - 1} bytes an archive may hold`,
		);
		expect(existsSync(to), "a part of it").toBe(false);
	});

	it("is not read where another program gzipped it, whose members say no length", () => {
		const { gz, to, dir } = beside(lines(1024));
		writeFileSync(gz, gzipSync(lines(1024)));

		expect(unzipFile(gz, to, MIB)).toBe(
			"its member at byte 0 is none a carry gzips",
		);
		expect(existsSync(join(dir, "out")), "a part of it").toBe(false);
	});

	it("is read through no link, and written over nothing that stands", async () => {
		const { from, gz, to, dir } = beside(lines(1024));
		await gzipFile(from, gz);
		const link = join(dir, "link.gz");
		symlinkSync(gz, link);
		writeFileSync(to, "stands");

		expect(unzipFile(link, join(dir, "other"), MIB)).toMatch(
			/^it couldn't be opened \(ELOOP\)$/,
		);
		expect(unzipFile(gz, to, MIB)).toMatch(/^no copy of it could be made/);
		expect(readFileSync(to, "utf8")).toBe("stands");
	});

	it("is said absent where it isn't there", () => {
		const { dir } = beside(Buffer.alloc(0));

		expect(unzipFile(join(dir, "none.gz"), join(dir, "out"), MIB)).toBe(
			"it couldn't be opened (ENOENT)",
		);
	});
});
