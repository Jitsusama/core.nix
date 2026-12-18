/**
 * What the sessions parked on this machine hear, kept from one landing
 * to the next: read once, read again when a marker comes or goes, and
 * never narrower than the markers say.
 */

import { mkdtempSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { parkedPath, writeParked } from "../../../lib/internal/session/park.ts";
import { parkedHere, SETTLED_AFTER_MS } from "../../../lib/mesh/parked-here.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import { parked } from "./support/parked.ts";

let folder: string;

/** The presences asked after, by session, and how often any was. */
let present: Map<string, Presence>;
let asked: number;
const presences = {
	of(session: string) {
		asked += 1;
		return present.get(session);
	},
};

/** Long enough after a marker was written that the folder has settled. */
const later = () => Date.now() + SETTLED_AFTER_MS + 1000;

/**
 * Wait until a change to a folder is stamped later than its last: a
 * disk stamps to the nearest few milliseconds, which the clock given
 * here skips past, and the wait stands in for.
 */
const pastTheStamp = () => new Promise((done) => setTimeout(done, 25));

/** Park a session: its marker, and its presence as `over` has it. */
function park(session: string, over: Partial<Presence> = {}) {
	writeParked(
		{
			session,
			sessionFile: `/sessions/${session}.jsonl`,
			cwd: "/home/cistern",
			addresses: over.addresses ?? parked.addresses,
			parkedAt: new Date().toISOString(),
			pid: 4242,
			wake: join(folder, `${session}.wake`),
		},
		folder,
	);
	present.set(session, { ...parked, session, ...over });
}

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "parked-here-"));
	present = new Map();
	asked = 0;
});

afterEach(() => {
	rmSync(folder, { recursive: true, force: true });
});

describe("what the peers parked here hear", () => {
	it("is each one's homes and groups, and the groups those are parts of", () => {
		park("s-parked", { groups: ["#harness/gate", "@80ECO2"] });
		const here = parkedHere(presences, folder, later);

		expect(here.mayHear(["@85PKB2"]), "its address").toBe(true);
		expect(here.mayHear(["@8859FF67"]), "its other address").toBe(true);
		expect(here.mayHear(["@80ECO2"]), "a home it follows").toBe(true);
		expect(here.mayHear(["#harness"]), "a group above its own").toBe(true);
		expect(here.mayHear(["@P9R1KI", "#repo/core"]), "another's").toBe(false);
	});

	it("is nothing where nobody is parked, with no presence asked after", () => {
		const here = parkedHere(presences, folder, later);

		expect(here.mayHear(["@85PKB2"]), "an address").toBe(false);
		expect(here.mayHear(["#all"]), "the machine's own group").toBe(false);
		expect(asked).toBe(0);
	});

	it("is asked after once, however many messages land while the markers stand", () => {
		park("s-parked");
		const here = parkedHere(presences, folder, later);
		here.mayHear(["@P9R1KI"]);
		const once = asked;

		for (let n = 0; n < 50; n++) here.mayHear(["@P9R1KI"]);

		expect(once).toBe(1);
		expect(asked, "after fifty more").toBe(once);
	});

	it("takes in a session that parks after it was read, and lets go one that wakes", async () => {
		park("s-parked");
		const here = parkedHere(presences, folder, later);
		expect(here.mayHear(["@4U90K6"]), "not parked yet").toBe(false);

		await pastTheStamp();
		park("s-second", { addresses: ["4U90K6"] });
		expect(here.mayHear(["@4U90K6"]), "parked since").toBe(true);

		await pastTheStamp();
		rmSync(parkedPath("s-second", folder));
		expect(here.mayHear(["@4U90K6"]), "woken since").toBe(false);
		expect(here.mayHear(["@85PKB2"]), "parked still").toBe(true);
	});

	// A disk stamps a change to the nearest few milliseconds, so a marker
	// written just after a read could leave the folder's times as read.
	it("keeps nothing read while the markers had only just changed", () => {
		park("s-parked");
		const here = parkedHere(presences, folder, () => Date.now());

		here.mayHear(["@P9R1KI"]);
		here.mayHear(["@P9R1KI"]);

		expect(asked, "read afresh each time").toBe(2);
	});

	it("is read afresh once it is forgotten, as the minute's look has it", () => {
		park("s-parked");
		const here = parkedHere(presences, folder, later);
		here.mayHear(["@P9R1KI"]);

		// A presence rewritten under markers that stand as they were.
		present.set("s-parked", { ...parked, addresses: ["P9R1KI"] });
		expect(here.mayHear(["@P9R1KI"]), "kept as read").toBe(false);
		here.forget();

		expect(here.mayHear(["@P9R1KI"]), "read afresh").toBe(true);
	});

	it("may be anything where a parked session's presence can't be read, and is asked again", () => {
		park("s-parked");
		present.delete("s-parked");
		const here = parkedHere(presences, folder, later);

		expect(here.mayHear(["@P9R1KI"]), "untold").toBe(true);
		expect(here.mayHear(["@P9R1KI"]), "untold still").toBe(true);
		expect(asked).toBe(2);
	});
});

/** Park a session whose presence is gone: it ended parked. */
function parkGone(session: string, addresses: string[]) {
	park(session, { addresses });
	present.delete(session);
}

// On 18 Dec 2026 four sessions that ended parked left a marker and no
// presence: every session beside them read all 45 parked presences
// twice a landing, and judged every landing in full, from then on.
describe("a parked session whose presence is still unread after a look", () => {
	it("is heard by what its marker says, and the rest is kept", () => {
		park("s-parked");
		parkGone("s-gone", ["4U90K6"]);
		const here = parkedHere(presences, folder, later);
		expect(here.mayHear(["@P9R1KI"]), "untold before a look").toBe(true);

		here.forget();

		expect(here.mayHear(["@P9R1KI"]), "another's").toBe(false);
		expect(here.mayHear(["@4U90K6"]), "its marker's address").toBe(true);
		expect(here.mayHear(["@85PKB2"]), "a parked peer's").toBe(true);
	});

	it("costs no read of a presence at the landings after", () => {
		park("s-parked");
		parkGone("s-gone", ["4U90K6"]);
		const here = parkedHere(presences, folder, later);
		here.mayHear(["@P9R1KI"]);
		here.forget();
		here.mayHear(["@P9R1KI"]);
		const once = asked;

		for (let n = 0; n < 50; n++) here.mayHear(["@P9R1KI"]);

		expect(asked - once, "presences asked after in fifty landings").toBe(0);
	});

	it("stays so through a look no landing came before", () => {
		parkGone("s-gone", ["4U90K6"]);
		const here = parkedHere(presences, folder, later);
		here.mayHear(["@P9R1KI"]);
		here.forget();
		here.forget();

		expect(here.mayHear(["@P9R1KI"]), "another's").toBe(false);
	});

	it("is heard by its presence once that is read", () => {
		parkGone("s-gone", ["4U90K6"]);
		const here = parkedHere(presences, folder, later);
		here.mayHear(["@P9R1KI"]);
		here.forget();
		expect(here.mayHear(["#harness"]), "by its marker").toBe(false);

		present.set("s-gone", {
			...parked,
			session: "s-gone",
			groups: ["#harness/gate"],
		});
		here.forget();

		expect(here.mayHear(["#harness"]), "by its presence").toBe(true);
	});

	it("leaves one that parks after the look untold until the next", async () => {
		parkGone("s-gone", ["4U90K6"]);
		const here = parkedHere(presences, folder, later);
		here.mayHear(["@P9R1KI"]);
		here.forget();
		expect(here.mayHear(["@P9R1KI"]), "told by the marker").toBe(false);

		await pastTheStamp();
		parkGone("s-unread", ["80ECO2"]);

		expect(here.mayHear(["@P9R1KI"]), "untold again").toBe(true);
		here.forget();
		expect(here.mayHear(["@P9R1KI"]), "told by both markers").toBe(false);
		expect(here.mayHear(["@80ECO2"]), "the newer marker's").toBe(true);
	});

	it("stays untold where its marker stands and can't be read", () => {
		parkGone("s-torn", ["4U90K6"]);
		writeFileSync(parkedPath("s-torn", folder), "{");
		const here = parkedHere(presences, folder, later);
		here.mayHear(["@P9R1KI"]);
		here.forget();

		expect(here.mayHear(["@P9R1KI"]), "untold after a look").toBe(true);
	});

	it("is nobody where its marker is of another boot", () => {
		parkGone("s-gone", ["4U90K6"]);
		const here = parkedHere(presences, folder, later);
		here.mayHear(["@P9R1KI"]);
		here.forget();

		utimesSync(parkedPath("s-gone", folder), 0, 0);
		here.forget();

		expect(here.mayHear(["@4U90K6"]), "parked before this boot").toBe(false);
	});
});
