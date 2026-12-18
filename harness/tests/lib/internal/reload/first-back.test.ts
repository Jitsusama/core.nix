import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	cameBack,
	didNotComeBack,
	FIRST_BACK_MS,
	goFirst,
	standingTo,
	versionLaid,
	wentNowhere,
} from "../../../../lib/internal/reload/first-back.ts";

let folder: string;

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "first-back-"));
});
afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

const AT = 1_000_000;

describe("the first session to take a version", () => {
	it("goes first where nobody has", () => {
		expect(goFirst("v2", "kestrel", { folder, now: AT })).toEqual({
			is: "first",
		});
	});

	it("is the only one of two that ask at once", () => {
		const first = goFirst("v2", "kestrel", { folder, now: AT });
		const second = goFirst("v2", "osprey", { folder, now: AT });

		expect(first.is).toBe("first");
		expect(second).toEqual({
			is: "wait",
			first: expect.objectContaining({ session: "kestrel", went: AT }),
		});
	});

	it("has the rest wait until it has come back, and then go", () => {
		goFirst("v2", "kestrel", { folder, now: AT });
		const waits = standingTo("v2", "osprey", { folder, now: AT + 5_000 });
		cameBack("kestrel", { folder, now: AT + 6_000 });

		expect(waits.is).toBe("wait");
		expect(standingTo("v2", "osprey", { folder, now: AT + 7_000 })).toEqual({
			is: "go",
		});
		expect(goFirst("v2", "skiff", { folder, now: AT + 8_000 })).toEqual({
			is: "go",
		});
	});

	it("has the rest stay at once where it says its reload failed", () => {
		goFirst("v2", "kestrel", { folder, now: AT });
		didNotComeBack("kestrel", "no runtime started", {
			folder,
			now: AT + 3_000,
		});

		expect(standingTo("v2", "osprey", { folder, now: AT + 4_000 })).toEqual({
			is: "stay",
			first: expect.objectContaining({ session: "kestrel" }),
			why: "no runtime started",
		});
	});

	it("has the rest stay once it has not come back inside the bound", () => {
		goFirst("v2", "kestrel", { folder, now: AT });

		const late = standingTo("v2", "osprey", {
			folder,
			now: AT + FIRST_BACK_MS,
		});

		expect(late).toEqual({
			is: "stay",
			first: expect.objectContaining({ session: "kestrel" }),
			why: "it had not come back 2 minutes after it went",
		});
	});

	it("goes first again where its own go left no word", () => {
		goFirst("v2", "kestrel", { folder, now: AT });

		expect(standingTo("v2", "kestrel", { folder, now: AT + 9 }).is).toBe(
			"first",
		);
		expect(
			goFirst("v2", "kestrel", { folder, now: AT + FIRST_BACK_MS + 1 }),
		).toEqual({ is: "first" });
		expect(
			standingTo("v2", "osprey", { folder, now: AT + FIRST_BACK_MS + 2 }).is,
		).toBe("wait");
	});

	it("goes first again where its own go failed, and the rest wait on it", () => {
		goFirst("v2", "kestrel", { folder, now: AT });
		didNotComeBack("kestrel", "no runtime started", { folder, now: AT + 1 });

		expect(goFirst("v2", "kestrel", { folder, now: AT + 5_000 })).toEqual({
			is: "first",
		});
		expect(standingTo("v2", "osprey", { folder, now: AT + 6_000 })).toEqual({
			is: "wait",
			first: expect.objectContaining({ session: "kestrel", went: AT + 5_000 }),
		});
	});

	it("holds nobody from the next version, and clears the one before", () => {
		goFirst("v2", "kestrel", { folder, now: AT });
		didNotComeBack("kestrel", "no runtime started", { folder, now: AT + 1 });

		expect(standingTo("v3", "osprey", { folder, now: AT + 2 })).toEqual({
			is: "go",
		});
		expect(goFirst("v3", "osprey", { folder, now: AT + 3 }).is).toBe("first");
		expect(readdirSync(folder)).toHaveLength(1);
	});

	it("keeps what became of the first where it says so twice", () => {
		goFirst("v2", "kestrel", { folder, now: AT });
		cameBack("kestrel", { folder, now: AT + 1 });
		didNotComeBack("kestrel", "late word", { folder, now: AT + 2 });

		expect(standingTo("v2", "osprey", { folder, now: AT + 3 })).toEqual({
			is: "go",
		});
	});

	it("lets the rest go once a first that failed has come back all the same", () => {
		goFirst("v2", "kestrel", { folder, now: AT });
		didNotComeBack("kestrel", "its host was busy", { folder, now: AT + 1 });
		// A reload somebody asked for in the first's window, which landed.
		cameBack("kestrel", { folder, now: AT + 9_000 });

		expect(standingTo("v2", "osprey", { folder, now: AT + 9_001 })).toEqual({
			is: "go",
		});
	});

	it("has the next to ask go first where the first's reload was never tried", () => {
		goFirst("v2", "kestrel", { folder, now: AT });
		wentNowhere("kestrel", { folder });

		expect(standingTo("v2", "osprey", { folder, now: AT + 1 })).toEqual({
			is: "go",
		});
		expect(goFirst("v2", "osprey", { folder, now: AT + 2 })).toEqual({
			is: "first",
		});
	});

	it("keeps a first's word of how it went where its go is taken back late", () => {
		goFirst("v2", "kestrel", { folder, now: AT });
		didNotComeBack("kestrel", "no runtime started", { folder, now: AT + 1 });
		wentNowhere("kestrel", { folder });

		expect(standingTo("v2", "osprey", { folder, now: AT + 2 }).is).toBe("stay");
	});

	it("holds nobody over no version, or a folder that can't be kept", () => {
		const file = join(folder, "a-file");
		writeFileSync(file, "");

		expect(goFirst("", "kestrel", { folder })).toEqual({ is: "go" });
		expect(goFirst("v2", "kestrel", { folder: join(file, "under") })).toEqual({
			is: "go",
		});
		expect(readdirSync(folder)).toEqual(["a-file"]);
	});
});

describe("what an install has now", () => {
	it("is named by the folder its link leads to, and changes as it moves", () => {
		const install = join(folder, "package");
		mkdirSync(join(install, "versions", "aaa"), { recursive: true });
		mkdirSync(join(install, "versions", "bbb"), { recursive: true });
		const link = join(install, "current");
		symlinkSync(join(install, "versions", "aaa"), link);
		const before = versionLaid([link]);
		rmSync(link);
		symlinkSync(join(install, "versions", "bbb"), link);

		expect(before).toBe(`${link}=aaa`);
		expect(versionLaid([link])).toBe(`${link}=bbb`);
		expect(versionLaid([])).toBe("");
	});
});
