import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	AT_ONCE,
	kernelText,
	PLAIN_AT_ONCE,
	textsPlainly,
} from "../../../../lib/internal/priority/kernel-file.ts";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "kernel-file-"));
});
afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

describe("reading many kernel files at once", () => {
	it("reads every one, a few at a time", async () => {
		const many = AT_ONCE * 20;
		for (let pid = 0; pid < many; pid++)
			writeFileSync(join(dir, `comm-${pid}`), `proc-${pid}\n`);
		const read = await Promise.all(
			Array.from({ length: many }, (_, pid) =>
				kernelText(join(dir, `comm-${pid}`)),
			),
		);
		expect(read, "each file's own text").toEqual(
			Array.from({ length: many }, (_, pid) => `proc-${pid}\n`),
		);
	});

	it("gives a failed read's turn to the next", async () => {
		const failing = Array.from({ length: AT_ONCE * 3 }, (_, at) =>
			kernelText(join(dir, `gone-${at}`)).catch(() => "gone"),
		);
		writeFileSync(join(dir, "after"), "still read\n");
		const after = kernelText(join(dir, "after"));
		expect(await Promise.all(failing), "each refused").toEqual(
			failing.map(() => "gone"),
		);
		expect(await after, "the read after them").toBe("still read\n");
	});
});

describe("reading many short kernel files plainly", () => {
	it("reads each in its order, and nothing for one gone", async () => {
		const many = PLAIN_AT_ONCE * 3 + 5;
		const gone = PLAIN_AT_ONCE + 1;
		for (let pid = 0; pid < many; pid++)
			if (pid !== gone)
				writeFileSync(join(dir, `comm-${pid}`), `proc-${pid}\n`);
		const read = await textsPlainly(
			Array.from({ length: many }, (_, pid) => join(dir, `comm-${pid}`)),
		);
		expect(read, "each file's own text, a process gone aside").toEqual(
			Array.from({ length: many }, (_, pid) =>
				pid === gone ? "" : `proc-${pid}\n`,
			),
		);
	});

	it("gives the loop a turn between its steps", async () => {
		for (let pid = 0; pid < PLAIN_AT_ONCE * 2; pid++)
			writeFileSync(join(dir, `comm-${pid}`), "node\n");
		let turned = false;
		setImmediate(() => {
			turned = true;
		});
		await textsPlainly(
			Array.from({ length: PLAIN_AT_ONCE * 2 }, (_, pid) =>
				join(dir, `comm-${pid}`),
			),
		);
		expect(turned, "what waited on the loop ran before the last step").toBe(
			true,
		);
	});

	it("reads a file larger than its first buffer whole", async () => {
		const path = join(dir, "stat");
		const text = "anon 4096\n".repeat(500);
		writeFileSync(path, text);
		expect(await textsPlainly([path], 16), "read on until its end").toEqual([
			text,
		]);
	});
});

describe("reading a kernel file", () => {
	it("reads a file larger than its first buffer whole", async () => {
		const path = join(dir, "stat");
		const text = "anon 4096\n".repeat(500);
		writeFileSync(path, text);
		expect(
			await kernelText(path, 16),
			"a file that fills the buffer is read on until its end",
		).toBe(text);
	});

	it("reads a file that fits its first buffer as it is", async () => {
		const path = join(dir, "comm");
		writeFileSync(path, "qemu-system-x86\n");
		expect(await kernelText(path), "a process's name, whole").toBe(
			"qemu-system-x86\n",
		);
		writeFileSync(path, "");
		expect(await kernelText(path), "an empty file reads as empty").toBe("");
	});

	it("rejects a file that isn't there, as open does", async () => {
		await expect(
			kernelText(join(dir, "gone")),
			"a process gone since it was listed is the caller's to treat",
		).rejects.toThrow(/ENOENT/);
	});
});

describe.skipIf(process.platform !== "linux")("on /proc", () => {
	it("reads a file the kernel says is empty whole", async () => {
		// Its figures move between two reads, so its fields are compared.
		const fields = (text: string) =>
			text.split("\n").map((line) => line.split(":", 1)[0]);
		const text = await kernelText("/proc/self/status");
		expect(text, "the file's first field").toMatch(/^Name:\t/);
		expect(fields(text), "every field a whole read gives").toEqual(
			fields(await readFile("/proc/self/status", "utf8")),
		);
	});
});
