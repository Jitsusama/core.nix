/**
 * A want read from a presence keeps the mark of a rehearsal's want
 * only where it is a question or a blocked run that says it plainly,
 * and a peer's presence says the mark in the want it shows first and
 * in every want it lists.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../lib/mesh/peer.ts";
import { wantFrom, wantId } from "../../../lib/mesh/want.ts";
import { session, surroundingsAt } from "./presence/support/presences.ts";

const SINCE = "2026-12-18T16:00:00.000Z";

/** A want of `kind` as a presence says it, with `more`. */
const written = (kind: string, more: object = {}) => ({
	kind,
	since: SINCE,
	said: "Which scope?",
	...more,
});

describe("a rehearsal's want, read from outside", () => {
	it.each([["question"], ["blocked"]])("keeps its mark on a %s", (kind) => {
		expect(wantFrom(written(kind, { rehearsal: true }))).toMatchObject({
			kind,
			rehearsal: true,
		});
	});

	// A marked want that releases something is a fault: shown as any.
	it.each([["approval"], ["secret-ask"]])(
		"reads no mark on a %s, which is shown as the want it is",
		(kind) => {
			const want = wantFrom(written(kind, { rehearsal: true }));

			expect(want?.kind).toBe(kind);
			expect(want).not.toHaveProperty("rehearsal");
		},
	);

	it.each([[false], ["true"], [1], [null]])(
		"reads no mark said as %o",
		(rehearsal) => {
			const want = wantFrom(written("question", { rehearsal }));

			expect(want?.kind).toBe("question");
			expect(want).not.toHaveProperty("rehearsal");
		},
	);

	it("says none on a want that says none", () => {
		const want = wantFrom(written("question"));

		expect(want?.kind).toBe("question");
		expect(want).not.toHaveProperty("rehearsal");
	});
});

describe("a rehearsal's want in its session's presence", () => {
	let root: string;
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "mesh-presence-"));
	});
	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});
	const question = {
		id: wantId("question", SINCE),
		kind: "question" as const,
		since: SINCE,
		said: "Which scope?",
	};

	it("bears its mark in the want shown and in the wants listed", () => {
		const peer = localPeer(surroundingsAt(root));

		peer.want({ ...question, rehearsal: true });

		const kept = surroundingsAt(root).presences.of(session);
		expect(kept?.wants).toMatchObject({ kind: "question", rehearsal: true });
		expect(kept?.wanting).toMatchObject([
			{ kind: "question", rehearsal: true, forPerson: true },
		]);
	});

	it("says no such word of any other want", () => {
		const peer = localPeer(surroundingsAt(root));

		peer.want(question);

		const kept = surroundingsAt(root).presences.of(session);
		expect(kept?.wants).not.toHaveProperty("rehearsal");
		expect(kept?.wanting?.[0]).not.toHaveProperty("rehearsal");
	});
});
