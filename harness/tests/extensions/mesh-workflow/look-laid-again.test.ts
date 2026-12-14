/**
 * Where a look laid again is kept on the raising it stood as, and
 * where it is not: the raising's count is what holds a pick to the ask
 * the person read, so it is kept only while what they were shown and
 * what they may answer are the same, and every other laying is raised
 * anew (our round on the first cut, 14 December).
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	forgetLookEnder,
	forgetLookTeller,
	raisedOn,
	raiseLook,
} from "../../../extensions/mesh-workflow/look-want.ts";
import {
	createWants,
	onWants,
	type WantEvent,
	type Wants,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import type { Look } from "../../../lib/mesh/looks/looks.ts";

const go = { value: "go", label: "Go Ahead", follows: "It merges." };
const wait = { value: "wait", label: "Not Yet" };
const choices = [go, wait];

let folder = "";

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "look-laid-again-"));
});

afterEach(() => {
	forgetLookTeller();
	forgetLookEnder();
	rmSync(folder, { recursive: true, force: true });
});

/** A look at a page offering the two choices, changed by `over`. */
function lookAt(target: string, over: Partial<Look> = {}): Look {
	return {
		v: 1,
		id: `look-${target}`,
		at: "2026-12-14T16:30:00.000Z",
		session: "s1",
		kind: "page",
		target,
		title: "The room's page",
		why: "",
		state: "waiting",
		happened: "The room drew its page.",
		matters: "You can see what it found.",
		choices,
		...over,
	};
}

/** A look at a file of the folder holding `content`. */
function lookAtFile(content: string, over: Partial<Look> = {}): Look {
	const target = join(folder, "report.md");
	writeFileSync(target, content);
	return lookAt(target, { kind: "file", ...over });
}

/** Wants bound to a bus, everything said on it, and what was told. */
function bound() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants();
	wants.bind(bus);
	const told: string[] = [];
	return { heard, wants, told, tell: (text: string) => told.push(text) };
}

/** The newest approval said standing. */
function standing(heard: readonly WantEvent[]) {
	const said = heard.at(-1);
	if (!(said && "since" in said)) throw new Error("none stands");
	return {
		id: wantId("approval", said.since),
		raised: said.ask?.raised,
		look: said.ask?.look,
		said: said.said,
	};
}

/** A file's look raised by a session that may read every file. */
function raiseFile(look: Look, wants: Wants, tell: (text: string) => void) {
	return raiseLook(look, tell, wants, () => true);
}

describe("a pick written for a look as it stood", () => {
	it("answers the same look laid again in other words", () => {
		const { heard, wants, told, tell } = bound();
		raiseLook(lookAt("https://example.test/a1"), tell, wants);
		const first = standing(heard);
		raiseLook(
			lookAt("https://example.test/a1", { title: "Said better" }),
			tell,
			wants,
		);

		expect(first.raised).toEqual(expect.any(Number));
		expect(
			wants.answer?.(first.id, { value: "Go Ahead" }, first.raised),
			"a pick on the raising he read was refused",
		).toBe(true);
		expect(told).toEqual([
			'The person picked "Go Ahead" on the look "Said better" (https://example.test/a1).',
		]);
	});

	// The thread folds what opens something else: «Go Ahead» pressed on
	// the first is no word on the second.
	it("answers no look that opens something else on its thread", () => {
		const { heard, wants, told, tell } = bound();
		raiseLook(lookAt("https://example.test/a2", { thread: "t" }), tell, wants);
		const first = standing(heard);
		raiseLook(lookAt("https://example.test/a3", { thread: "t" }), tell, wants);

		expect(first.raised).toEqual(expect.any(Number));
		expect(
			wants.answer?.(first.id, { value: "Go Ahead" }, first.raised),
			"a pick on the look before it was taken for this one",
		).toBe(false);
		expect(told).toEqual([]);
		expect(standing(heard).look).toMatchObject({
			target: "https://example.test/a3",
		});
	});

	it("answers no file's look whose file reads otherwise now", () => {
		const { heard, wants, told, tell } = bound();
		raiseFile(lookAtFile("Delete the old store."), wants, tell);
		const first = standing(heard);
		raiseFile(lookAtFile("Delete both stores."), wants, tell);

		expect(first.raised).toEqual(expect.any(Number));
		expect(
			wants.answer?.(first.id, { value: "Go Ahead" }, first.raised),
			"a pick on the file as it read was taken for what it reads now",
		).toBe(false);
		expect(told).toEqual([]);
		expect(standing(heard).look).toMatchObject({
			text: "Delete both stores.",
		});
	});
});

describe("a look laid again that keeps its raising", () => {
	it("carries its file's words still, where the file reads the same", () => {
		const { heard, wants, tell } = bound();
		raiseFile(lookAtFile("Delete the old store."), wants, tell);
		const first = standing(heard);

		raiseFile(
			lookAtFile("Delete the old store.", { title: "Said better" }),
			wants,
			tell,
		);

		const now = standing(heard);
		expect(first.raised).toEqual(expect.any(Number));
		expect(now.raised, "the same file in other words rang again").toBe(
			first.raised,
		);
		expect(now.look).toMatchObject({
			title: "Said better",
			text: "Delete the old store.",
		});
	});

	it("comes up saying its new words once the look over it is answered", () => {
		const { heard, wants, tell } = bound();
		raiseLook(lookAt("https://example.test/b1"), tell, wants);
		raiseLook(
			lookAt("https://example.test/b2", { title: "The other" }),
			tell,
			wants,
		);
		raiseLook(
			lookAt("https://example.test/b1", {
				title: "Said better",
				happened: "The room drew its page again.",
			}),
			tell,
			wants,
		);

		wants.answer?.(standing(heard).id, { value: "Go Ahead" });

		const said = heard.at(-1);
		expect(said).toMatchObject({
			said: "Look: Said better",
			ask: { look: { title: "Said better" } },
		});
		expect(said && "asked" in said ? said.asked : "").toContain(
			"drew its page again",
		);
	});
});

describe("a look laid again that is raised anew", () => {
	it("is one where it takes the place of two raisings, and leaves one", () => {
		const { heard, wants, tell } = bound();
		raiseLook(lookAt("https://example.test/c1"), tell, wants);
		raiseLook(lookAt("https://example.test/c2", { thread: "t" }), tell, wants);
		const before = standing(heard);

		raiseLook(lookAt("https://example.test/c1", { thread: "t" }), tell, wants);

		expect(before.raised).toEqual(expect.any(Number));
		expect(standing(heard).raised).not.toBe(before.raised);
		expect(raisedOn(wants).map((one) => one.target)).toEqual([
			"https://example.test/c1",
		]);
	});

	// A gate's answer ends the kind whole: the look's raising is gone,
	// and a laying kept on it would be shown to nobody.
	it("is one where its raising no longer stands", () => {
		const { heard, wants, tell } = bound();
		raiseLook(lookAt("https://example.test/c3"), tell, wants);
		wants.end("approval");
		expect(heard.at(-1)).toEqual({ kind: "approval", said: null });

		const listed = raiseLook(lookAt("https://example.test/c3"), tell, wants);

		expect(listed, "it is said to nobody").toBe(true);
		expect(standing(heard).said).toBe("Look: The room's page");
	});

	it("is one on wants of a copy that can change no look in place", () => {
		const { heard, wants, tell } = bound();
		const older: Wants = { ...wants, relook: undefined, resay: undefined };
		raiseLook(lookAt("https://example.test/c4"), tell, older);
		const first = standing(heard);

		raiseLook(
			lookAt("https://example.test/c4", { title: "Said better" }),
			tell,
			older,
		);

		expect(first.raised).toEqual(expect.any(Number));
		expect(standing(heard).raised).not.toBe(first.raised);
		expect(standing(heard).said).toBe("Look: Said better");
	});

	// A reload keeps the list a copy of before wrote, which says neither
	// what a look offered nor which look its answer is told of.
	it("is one over a raising kept by a copy of before this", () => {
		const { heard, wants, tell } = bound();
		raiseLook(lookAt("https://example.test/c5"), tell, wants);
		const first = standing(heard);
		const all = raisedOn(wants);
		const [kept] = all;
		if (kept === undefined) throw new Error("nothing was kept");
		const { kind, target, lower } = kept;
		all.splice(0, 1, { kind, target, lower } as (typeof all)[number]);

		raiseLook(
			lookAt("https://example.test/c5", { title: "Said better" }),
			tell,
			wants,
		);

		expect(first.raised).toEqual(expect.any(Number));
		expect(standing(heard).raised).not.toBe(first.raised);
		expect(standing(heard).said).toBe("Look: Said better");
	});
});
