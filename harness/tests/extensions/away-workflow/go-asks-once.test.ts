/**
 * One ask rings once. A call a guard gates raises a panel, which
 * stands on the person's list as an approval; where the call runs in
 * the background its session may end a reply meanwhile, and a reply
 * closing on a `Needs you:` line that asks them to approve that call
 * stood beside the approval as a question. On 17 December one
 * session's approval stood from 17:24:23.576Z and its question from
 * 17:26:00.075Z, and the launcher rang for each, 96 seconds apart,
 * for the one go they were asked.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Folded } from "../../../extensions/away-workflow/folded.ts";
import { hereWants } from "../../../extensions/away-workflow/here.ts";
import { keptWants } from "../../../extensions/away-workflow/kept-wants.ts";
import {
	forgetLookEnder,
	forgetLookTeller,
	raiseLook,
} from "../../../extensions/mesh-workflow/look-want.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import type { KeptWant } from "../../../lib/internal/session/kept-wants.ts";
import { TAKEN } from "../../../lib/internal/session/took.ts";
import {
	createOwnWants,
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";
import { lookAt } from "../mesh-workflow/support/looks.ts";

/** The times the session's file held, on 17 December. */
const CALLED = Date.parse("2026-12-17T17:24:19.153Z");
const PANEL = Date.parse("2026-12-17T17:24:23.576Z");
const SAID_AGAIN = Date.parse("2026-12-17T17:26:00.062Z");
const minutes = (count: number) => SAID_AGAIN + count * 60_000;

const GO = "Allow the write to the gateway?";
const NEEDS = "approve the gateway write the panel asks for";
const OTHER = "say which of the two machines to keep";
/** A reply that closes on the mark, asking `line`. */
const reply = (line: string) =>
	`The script waits on its write.\n\nNeeds you: ${line}`;

beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"], now: CALLED });
	forgetWants();
});

afterEach(() => {
	vi.useRealTimers();
	forgetLookTeller();
	forgetLookEnder();
	forgetWants();
});

interface Session {
	/** A guard's panel rises at `at` as an approval; answers what lowers it. */
	gates(at: number): () => void;
	/** A call is held for the person's return at `at`. */
	holds(at: number): void;
	/** A run lays a look they can answer at `at`. */
	lays(at: number): void;
	/** The person writes at `at`, and a reply is to answer it. */
	writes(at: number): void;
	/** A run ends at `at` on `text`, judged as of `ended` where that is earlier. */
	ends(text: string, at: number, ended?: number): void;
	/** Each want said, as a launcher rings for it. */
	rang(): string[];
	/** What the session's file keeps. */
	kept(): readonly KeptWant[];
	/** What the session's log says of asks folded. */
	logged(): readonly Folded[];
}

/** A session of its own, its person not away, and what a launcher hears of it. */
function session<T>(name: string, body: (at: Session) => T): T {
	const key = `go-asks-once-${name}`;
	return withSession(key, () => {
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		let file: readonly KeptWant[] = [];
		const logged: Folded[] = [];
		const ctx = {
			sessionManager: { getSessionId: () => key },
			isIdle: () => true,
		};
		const wants = sessionWants();
		const kept = keptWants(createOwnWants(wants), {
			session: () => key,
			load: () => file,
			taken: () => undefined,
			save: (_session, standing) => {
				file = [...standing];
			},
			folded: (fold) => logged.push(fold),
		});
		const here = hereWants(kept);
		const deaf = here.hears(bus);
		wants.bind(bus);
		const choices = [
			{ value: "allow", label: "Allow" },
			{ value: "deny", label: "Deny" },
		];
		try {
			return body({
				gates: (at) => {
					vi.setSystemTime(at);
					const ask = { choices, take: () => TAKEN };
					return wants.raise("approval", GO, new Date(at), ask);
				},
				holds: (at) => {
					vi.setSystemTime(at);
					const said = "1 call held until you are back";
					wants.raise("approval", said, new Date(at), undefined, said, true);
				},
				lays: (at) => {
					vi.setSystemTime(at);
					const look = lookAt("https://example.test/pull/7", {
						at: new Date(at).toISOString(),
						choices: [{ value: "go", label: "Go Ahead" }],
					});
					raiseLook(look, () => undefined, wants);
				},
				writes: (at) => {
					here.wrote(at, true);
				},
				ends: (text, at, ended = at) => {
					vi.setSystemTime(at);
					here.settled(ctx as never, text, ended);
				},
				rang: () =>
					heard.flatMap((one) =>
						one.said === null ? [] : [`${one.kind}: ${one.said}`],
					),
				kept: () => file,
				logged: () => logged,
			});
		} finally {
			deaf();
			wants.end("approval");
			wants.end("question");
			wants.unbind(bus);
		}
	});
}

describe("a closing line that asks for a go a gate already asks", () => {
	it("rings nothing beside the approval that stands, at the times of 17 December", () => {
		session("once", (at) => {
			at.gates(PANEL);
			at.ends(reply(NEEDS), SAID_AGAIN);
			expect(at.rang()).toEqual([`approval: ${GO}`]);
			expect(at.kept()).toEqual([]);
		});
	});

	it("says in the log that the line was left to the go, and since when that stood", () => {
		session("logged", (at) => {
			at.gates(PANEL);
			at.ends(reply(NEEDS), SAID_AGAIN);
			expect(at.logged()).toEqual([
				{ asked: NEEDS, go: new Date(PANEL).toISOString() },
			]);
		});
	});

	it("is left to the go again where a later reply ends on it and the go still stands", () => {
		session("again", (at) => {
			at.gates(PANEL);
			at.ends(reply(NEEDS), SAID_AGAIN);
			at.ends(reply(NEEDS), minutes(2));
			expect(at.rang()).toEqual([`approval: ${GO}`]);
		});
	});
});

describe("a closing line no go asks", () => {
	it("is said once the go is answered and a later reply ends on it", () => {
		session("answered", (at) => {
			const lower = at.gates(PANEL);
			at.ends(reply(NEEDS), SAID_AGAIN);
			lower();
			at.ends(reply(OTHER), minutes(2));
			expect(at.rang().at(-1)).toBe(`question: ${OTHER}`);
		});
	});

	it("is said where the go rose only after the reply that asks had ended", () => {
		session("after", (at) => {
			at.gates(minutes(1));
			at.ends(reply(OTHER), minutes(1), SAID_AGAIN);
			expect(at.rang()).toContain(`question: ${OTHER}`);
		});
	});

	it("is said beside a call held for their return, which asks nothing of them now", () => {
		session("held", (at) => {
			at.holds(PANEL);
			at.ends(reply(OTHER), SAID_AGAIN);
			expect(at.rang()).toContain(`question: ${OTHER}`);
		});
	});

	it("is said beside a look an earlier run laid, which the look's own rule weighs", () => {
		session("look", (at) => {
			at.lays(PANEL);
			at.ends("Laid a look.", PANEL + 1000);
			at.ends(reply(OTHER), SAID_AGAIN);
			expect(at.rang()).toContain(`question: ${OTHER}`);
			expect(at.logged().filter((one) => "go" in one)).toEqual([]);
		});
	});

	it("is said where a question stood by itself before the go rose", () => {
		session("stood", (at) => {
			at.ends(reply(OTHER), CALLED);
			at.gates(PANEL);
			at.ends(reply(NEEDS), SAID_AGAIN);
			expect(at.rang()).toContain(`question: ${NEEDS}`);
		});
	});

	it("is said where the reply answers a line of theirs, whose words they wait for", () => {
		session("answers", (at) => {
			at.writes(CALLED);
			at.gates(PANEL);
			at.ends(reply(NEEDS), SAID_AGAIN);
			expect(at.rang()).toContain(`question: ${NEEDS}`);
		});
	});
});
