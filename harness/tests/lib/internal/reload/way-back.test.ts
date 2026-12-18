import {
	appendFileSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type Going,
	LANDED,
	notLandedText,
	recordPath,
	SAID,
	sayGoing,
	stepTaken,
	unfinished,
	wayBack,
	wentOf,
} from "../../../../lib/internal/reload/way-back.ts";

let folder: string;

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "way-back-"));
});
afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

const going = (over: Partial<Going> = {}): Going => ({
	session: "kestrel-1",
	at: "2026-01-02T03:04:05.000Z",
	by: "agent",
	reason: "try the new footer",
	from: "/install/versions/a",
	onto: "/trees/footer",
	...wayBack("kestrel-1", "/work", false),
	...over,
});

describe("a reload's record", () => {
	it("is whole on disk before any step is taken", () => {
		const path = sayGoing(going(), folder);

		expect(path).toBe(recordPath("kestrel-1", folder));
		expect(JSON.parse(readFileSync(path ?? "", "utf8"))).toEqual(going());
	});

	it("says how the session comes back and the way by hand", () => {
		const plain = wayBack("kestrel-1", "/work", false);
		const held = wayBack("kestrel-1", "/work", true);

		expect(plain.comesBack).toContain("same session");
		expect(plain.byHand).toContain("pi --session kestrel-1");
		expect(plain.byHand).toContain("/work");
		expect(held.comesBack).toContain("host");
		expect(held.byHand).toContain("/harness reload");
	});

	it("keeps each step as it is taken, in order", () => {
		sayGoing(going(), folder);
		stepTaken("kestrel-1", "pi's reload was called", undefined, folder);
		stepTaken("kestrel-1", "pi's reload returned", "nothing started", folder);

		expect(wentOf("kestrel-1", folder)?.steps).toEqual([
			expect.objectContaining({ step: "pi's reload was called" }),
			expect.objectContaining({
				step: "pi's reload returned",
				why: "nothing started",
			}),
		]);
	});

	it("replaces the record of the reload before it", () => {
		sayGoing(going(), folder);
		stepTaken("kestrel-1", LANDED, undefined, folder);
		sayGoing(going({ reason: "again" }), folder);

		const went = wentOf("kestrel-1", folder);
		expect(went?.going.reason).toBe("again");
		expect(went?.steps).toEqual([]);
	});

	it("reads as unfinished until it lands or its failure is said", () => {
		sayGoing(going(), folder);
		stepTaken("kestrel-1", "pi's reload was called", undefined, folder);
		const cut = wentOf("kestrel-1", folder);
		stepTaken("kestrel-1", SAID, undefined, folder);
		const said = wentOf("kestrel-1", folder);
		sayGoing(going(), folder);
		stepTaken("kestrel-1", LANDED, undefined, folder);
		const landed = wentOf("kestrel-1", folder);

		expect(
			[cut, said, landed].map((went) => went && unfinished(went)),
			"cut short, said, landed",
		).toEqual([true, false, false]);
	});

	it("leaves out a line cut short as its process was killed", () => {
		sayGoing(going(), folder);
		stepTaken("kestrel-1", "pi's reload was called", undefined, folder);
		appendFileSync(recordPath("kestrel-1", folder), '{"step":"pi\'s rel');

		expect(wentOf("kestrel-1", folder)?.steps).toHaveLength(1);
	});

	it("says nothing of a session that keeps none, or one nobody can read", () => {
		writeFileSync(recordPath("osprey-2", folder), "not a record\n");

		expect(wentOf("kestrel-1", folder)).toBeUndefined();
		expect(wentOf("osprey-2", folder)).toBeUndefined();
	});

	it("stops no reload where its folder can't be written", () => {
		const file = join(folder, "a-file");
		writeFileSync(file, "");

		expect(sayGoing(going(), join(file, "under"))).toBeUndefined();
		expect(() =>
			stepTaken("kestrel-1", "a step", undefined, join(file, "under")),
		).not.toThrow();
	});
});

describe("what a session is told of a reload that never landed", () => {
	it("names what it went for, each step, where it stopped and the record", () => {
		sayGoing(going(), folder);
		stepTaken("kestrel-1", "pi's reload was called", undefined, folder);
		stepTaken(
			"kestrel-1",
			"pi's reload returned",
			"no runtime started",
			folder,
		);
		const went = wentOf("kestrel-1", folder);

		const said = went ? notLandedText(went, "It runs the install.") : "";

		expect(said).toContain("began at 2026-01-02T03:04:05.000Z");
		expect(said).toContain("from /install/versions/a onto /trees/footer");
		expect(said).toContain("its model, with the reload tool");
		expect(said).toContain("pi's reload was called (");
		expect(said).toContain("no runtime started");
		expect(said).toContain('Nothing was written after "pi\'s reload returned"');
		expect(said).toContain("It runs the install.");
		expect(said).toContain(recordPath("kestrel-1", folder));
	});

	it("says a reload that wrote no step was cut before pi's reload", () => {
		sayGoing(going({ by: "self" }), folder);
		const went = wentOf("kestrel-1", folder);

		const said = went ? notLandedText(went, "It runs the install.") : "";

		expect(said).toContain("the session itself, since its install moved");
		expect(said).toContain("cut before pi's reload was called");
	});
});
