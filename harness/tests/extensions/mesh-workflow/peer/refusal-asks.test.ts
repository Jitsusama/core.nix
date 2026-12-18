/**
 * A carry refused for a background command is put to its idle session
 * as a turn, since only the session knows whether the command just
 * waits. On 18 December 2026 a session stayed on a machine being
 * emptied for a wake it had written in python, read its refusal in no
 * turn, and left only when another session asked it to stop the wake.
 */

import { describe, expect, it } from "vitest";
import {
	REFUSAL_KEPT_AGAIN_MS,
	type RefusalKeeper,
	refusalKeeping,
} from "../../../../extensions/mesh-workflow/peer/refusal-kept.ts";

/** Why a node's carry is refused for a session's background command. */
const HELD_BY_WAKE =
	'it holds a lease (heavy on background j2143: python3 -c "import time,calendar; t=calendar.timegm((2026,1...)';

/** Why one is refused for a build, which names no job. */
const HELD_BY_BUILD = "it holds a lease (heavy on build)";

/** A session that keeps what it is told, by how it was told. */
function keeper(over: Partial<RefusalKeeper> = {}) {
	const asked: string[] = [];
	const noted: string[] = [];
	let at = 1_000;
	const keep = refusalKeeping({
		idle: () => true,
		taken: () => false,
		note: (text, asks) => {
			(asks === true ? asked : noted).push(text);
		},
		say: () => undefined,
		now: () => at,
		...over,
	});
	return {
		asked,
		noted,
		keep,
		pass: (ms: number) => {
			at += ms;
		},
	};
}

describe("a carry refused for a background command", () => {
	it("is put to its idle session as a turn, saying how a wait is said", async () => {
		const { asked, noted, keep } = keeper();

		await keep("a carry to skiff", "skiff", HELD_BY_WAKE);

		expect(noted).toEqual([]);
		expect(asked).toHaveLength(1);
		expect(asked[0]).toContain(
			"This session refused a carry to skiff: it holds a lease (heavy on background j2143:",
		);
		expect(asked[0]).toContain("If j2143 only waits");
		expect(asked[0]).toContain("`sleep SECONDS; echo WORD`");
		expect(asked[0]).toContain("If j2143 is work, leave it");
	});

	it("is asked once for its job in the hour, whichever machine the next carry names", async () => {
		const { asked, noted, keep, pass } = keeper();

		await keep("a carry to skiff", "skiff", HELD_BY_WAKE);
		pass(60_000);
		await keep("a carry to tern", "tern", HELD_BY_WAKE);

		expect(asked).toHaveLength(1);
		expect(noted).toHaveLength(1);
		expect(noted[0]).toContain("This session refused a carry to tern");
		expect(noted[0]).toContain("If j2143 only waits");
	});

	it("is asked again once the hour has passed", async () => {
		const { asked, keep, pass } = keeper();

		await keep("a carry to skiff", "skiff", HELD_BY_WAKE);
		pass(REFUSAL_KEPT_AGAIN_MS);
		await keep("a carry to skiff", "skiff", HELD_BY_WAKE);

		expect(asked).toHaveLength(2);
	});

	it("is said to no session in a run, whose turn is not this one's to start", async () => {
		const { asked, noted, keep } = keeper({ idle: () => false });

		await keep("a carry to skiff", "skiff", HELD_BY_WAKE);

		expect([asked, noted]).toEqual([[], []]);
	});
});

describe("a carry refused for anything else", () => {
	it("is a note as it was, which starts no turn and says nothing of waits", async () => {
		const { asked, noted, keep } = keeper();

		await keep("a carry to skiff", "skiff", HELD_BY_BUILD);

		expect(asked).toEqual([]);
		expect(noted).toHaveLength(1);
		expect(noted[0]).toContain(
			"This session refused a carry to skiff: it holds a lease (heavy on build). Nothing was carried; it stays here, working.",
		);
		expect(noted[0]).not.toContain("only waits");
	});
});
