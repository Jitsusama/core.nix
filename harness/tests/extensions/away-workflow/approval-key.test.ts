/**
 * The person's key on an approval of a session's is something of
 * theirs come for the question that stands beside it.
 *
 * On 17 December 2026 a session's question rose at 20:59:47Z, its
 * person answered an approval of that session by a key, and at
 * 21:23:28Z the session said another question in its place: the row
 * kept its start and rang nothing, since only a line or a pick of
 * theirs was read as theirs. The entry a gate's panel writes as it
 * settles says the road its answer came by, so the key is read from
 * it: which entries are a key of theirs, and that hearing one keeps
 * its time on the question and nothing else of it.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	keysHeardToo,
	personsKey,
} from "../../../extensions/away-workflow/approval-key.ts";
import { hereWants } from "../../../extensions/away-workflow/here.ts";
import { keptWants } from "../../../extensions/away-workflow/kept-wants.ts";
import {
	type GateAnswered,
	type GuardReport,
	sayGuardReport,
} from "../../../lib/guardian/report.ts";
import type { KeptWant } from "../../../lib/internal/session/kept-wants.ts";
import type { OwnWants } from "../../../lib/internal/session/wants.ts";

const ASK = "may I merge the change.";
const ROSE = Date.parse("2026-12-17T20:59:47.000Z");
const KEY = Date.parse("2026-12-17T20:59:48.000Z");

/** A gate's entry of the kind given, answered as said, with all a report can hold. */
const entry = (
	kind: GuardReport["kind"],
	answered?: GateAnswered,
): GuardReport => ({
	guard: "writes",
	kind,
	title: "Run send_message",
	body: "to #ops: the body no file may hold",
	notes: ["a mark under the body"],
	counted: true,
	...(answered ? { answered } : {}),
});

beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"], now: ROSE });
});

afterEach(() => {
	vi.useRealTimers();
});

describe("an approval's entry that says a key of the person's answered it", () => {
	it.each([
		["Enter in its window", "approved", { road: "window", choice: "enter" }],
		["a key of the panel's", "rejected", { road: "window", choice: "r" }],
		[
			"a choice its gate named",
			"answered",
			{ road: "window", choice: "later" },
		],
		["Escape in its window", "rejected", { road: "window" }],
		["a pick from their list", "approved", { road: "list", choice: "enter" }],
	] as const)("is one answered by %s", (_how, kind, answered) => {
		const report = entry(kind, { waitedMs: 3_120, ...answered });

		expect(personsKey(report), "the key is theirs").toBe(true);
	});

	it.each(["approved", "rejected"] as const)(
		"is one %s by a pick where pi draws no panel",
		(kind) => {
			expect(personsKey(entry(kind)), "the pick is theirs").toBe(true);
		},
	);

	it("is one whichever way it reads, since Enter with a note may be a refusal", () => {
		const noted = { road: "window", waitedMs: 900, noted: true } as const;
		const report = entry("approved", { ...noted, choice: "enter" });

		expect(personsKey(report), "the key is theirs").toBe(true);
	});

	it.each([
		["a stop", "stop"],
		["its asker", "closer"],
	] as const)(
		"is none where %s took the panel, which nobody answered",
		(_who, road) => {
			const report = entry("unanswered", { road, waitedMs: 5 });

			expect(personsKey(report), "nobody pressed a key").toBe(false);
		},
	);

	it("is none where the panel never had a screen, rejected by a key nobody pressed", () => {
		const report = entry("rejected", { road: "window", waitedMs: 0 });

		expect(personsKey(report), "nobody pressed a key").toBe(false);
	});

	it.each([
		"shown",
		"waved",
		"overridden",
		"fixed",
		"said",
		"held",
		"unanswered",
		"asked",
		"answered",
		"refused",
	] as const)("is none where a guard reports %s with no answer", (kind) => {
		expect(personsKey(entry(kind)), "nobody answered it").toBe(false);
	});
});

/** A session's kept wants hearing its bus, and what its file and log hold. */
function hearing() {
	const bus = createEventBus();
	let file: readonly KeptWant[] = [];
	const logged: unknown[] = [];
	const said: unknown[] = [];
	const inner: OwnWants = {
		say: (...all) => said.push(all),
		settle: (kind) => said.push([kind, null]),
	};
	const wants = keptWants(inner, {
		session: () => "sess-1",
		load: () => file,
		taken: () => undefined,
		save: (_session, standing) => {
			file = [...standing];
		},
		askedAgain: (one) => logged.push(one),
		written: (ask) => logged.push(ask),
		folded: (fold) => logged.push(fold),
	});
	const deaf = hereWants(wants).hears(bus);
	return { bus, wants, deaf, said, logged, file: () => file };
}

describe("a session hearing its guards' reports", () => {
	it("keeps the second their key came on the question that stands, and no more", () => {
		const { bus, wants, deaf, said, logged, file } = hearing();
		wants.say("question", ASK, new Date(ROSE));
		said.length = 0;
		vi.setSystemTime(KEY);

		sayGuardReport(
			bus,
			entry("approved", {
				road: "window",
				waitedMs: 3_120,
				kind: "tool",
				name: "send_message",
				choice: "enter",
				noted: true,
			}),
		);
		deaf();

		expect(file()).toEqual([
			{
				kind: "question",
				said: ASK,
				since: new Date(ROSE).toISOString(),
				heardAt: new Date(KEY).toISOString(),
			},
		]);
		expect(said, "nothing is said of it").toEqual([]);
		expect(logged, "nothing is logged of it").toEqual([]);
	});

	it("keeps none for a panel a stop took", () => {
		const { bus, wants, deaf, file } = hearing();
		wants.say("question", ASK, new Date(ROSE));

		sayGuardReport(bus, entry("unanswered", { road: "stop", waitedMs: 40 }));
		deaf();

		expect(file()[0]).not.toHaveProperty("heardAt");
	});

	it("hears no more once the hearing is stopped", () => {
		const { bus, wants, deaf, file } = hearing();
		wants.say("question", ASK, new Date(ROSE));
		deaf();

		sayGuardReport(bus, entry("approved", { road: "list", waitedMs: 9_000 }));

		expect(file()[0]).not.toHaveProperty("heardAt");
	});

	it("costs the report nothing where the time can't be kept", () => {
		const bus = createEventBus();
		const stopped: string[] = [];
		const deaf = keysHeardToo(
			bus,
			{
				keyCame: () => {
					throw new Error("the file is gone");
				},
			},
			() => stopped.push("the hearing beside it"),
		);

		expect(() =>
			sayGuardReport(bus, entry("approved", { road: "list", waitedMs: 1 })),
		).not.toThrow();
		deaf();

		expect(stopped).toEqual(["the hearing beside it"]);
	});
});
