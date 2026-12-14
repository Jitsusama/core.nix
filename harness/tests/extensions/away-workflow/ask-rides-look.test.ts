/**
 * One ask is one want. On a machine whose looks reach the person as
 * wants, a run that lays a look he can answer and then ends on a line
 * asking him said the ask twice: the look's approval, and a question
 * for the line. On 14 December one session's approval stood from
 * 17:59:38Z and its question from 18:00:07Z, and the launcher rang
 * for each, 29 seconds apart, for the one thing he was asked.
 */

import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { hereWants } from "../../../extensions/away-workflow/here.ts";
import { keptWants } from "../../../extensions/away-workflow/kept-wants.ts";
import {
	forgetLookEnder,
	forgetLookTeller,
	lowerLook,
	raiseLook,
	raiseStanding,
} from "../../../extensions/mesh-workflow/look-want.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	createOwnWants,
	onWants,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { lookAt } from "../mesh-workflow/support/looks.ts";

/** When the session's wants begin to be read, and each second after. */
const BEGAN = Date.parse("2026-12-14T17:59:00.000Z");
const second = (count: number) => BEGAN + count * 1000;

const PAGE = "https://example.test/pull/7";
const PICK = "Needs you: pick Go Ahead or Not Yet on the look";
const OTHER = "Needs you: say which of the two machines to keep";
const choices = [
	{ value: "go", label: "Go Ahead" },
	{ value: "wait", label: "Not Yet" },
];

beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"], now: BEGAN });
});

afterEach(() => {
	vi.useRealTimers();
	forgetLookTeller();
	forgetLookEnder();
});

/**
 * A session of its own, its person not away, on a machine whose looks
 * are said as wants: what a launcher hears of it, a look laid, and a
 * run ended.
 */
function session<T>(name: string, body: (at: Session) => T): T {
	return withSession(`ask-rides-look-${name}`, () => {
		const wants = sessionWants();
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		wants.bind(bus);
		const kept = keptWants(createOwnWants(wants), {
			session: () => name,
			load: () => [],
			taken: () => undefined,
			save: () => undefined,
		});
		let here = hereWants(kept);
		let runs = false;
		const ctx = {
			sessionManager: { getSessionId: () => name },
			isIdle: () => !runs,
		};
		const look = (at: number, over: Parameters<typeof lookAt>[1]) =>
			lookAt(PAGE, { at: new Date(at).toISOString(), choices, ...over });
		try {
			return body({
				lays: (at, over = {}) => {
					vi.setSystemTime(at);
					runs = true;
					raiseLook(look(at, over), () => undefined, wants);
				},
				stood: (at, dated) => {
					vi.setSystemTime(at);
					raiseStanding([look(dated, {})], () => undefined, wants);
				},
				ends: (text, at) => {
					vi.setSystemTime(at);
					runs = false;
					here.settled(ctx as never, text, at);
				},
				stops: (at) => {
					runs = false;
					here.passed(at);
				},
				writes: (at, awaited) => {
					here.wrote(at, awaited);
				},
				leaves: (running = false) => {
					runs = running;
					lowerLook("page", PAGE, wants);
				},
				gated: () => wants.end("approval"),
				reloads: (at) => {
					vi.setSystemTime(at);
					here = hereWants(kept);
				},
				picks: (label) => {
					const said = heard.filter((one) => one.kind === "approval").at(-1);
					if (!(said && "since" in said)) throw new Error("no look stands");
					const id = wantId("approval", said.since);
					return wants.answer?.(id, { value: label }, said.ask?.raised);
				},
				rang: () =>
					heard.flatMap((one) =>
						one.said === null ? [] : [`${one.kind}: ${one.said}`],
					),
				ended: () =>
					heard.flatMap((one) => (one.said === null ? [one.kind] : [])),
			});
		} finally {
			wants.end("approval");
			wants.end("question");
			wants.unbind(bus);
		}
	});
}

interface Session {
	/** A run lays a look he can answer at `at`, changed by `over`. */
	lays(at: number, over?: Parameters<typeof lookAt>[1]): void;
	/** A start at `at` raises again a look its record dates `dated`. */
	stood(at: number, dated: number): void;
	/** A run ends at `at` on `text`. */
	ends(text: string, at: number): void;
	/** A run is stopped at `at`, judged by nothing. */
	stops(at: number): void;
	/** He writes at `at`; `awaited` is whether a reply answers it. */
	writes(at: number, awaited?: boolean): void;
	/** The look leaves unanswered, at rest or with a run `running`. */
	leaves(running?: boolean): void;
	/** His answer to a gate ends every approval the session asks. */
	gated(): void;
	/** The harness is loaded again at `at`. */
	reloads(at: number): void;
	/** He picks `label` on the look that stands. */
	picks(label: string): boolean | undefined;
	/** Each want said to the launcher, in order: its kind and its line. */
	rang(): string[];
	/** Each kind that ended, in order. */
	ended(): string[];
}

const LOOK = "approval: Look: The room's page";
const ask = (line: string) => `question: ${line.slice("Needs you: ".length)}`;

describe("a run that lays a look he can answer and ends asking him", () => {
	it("says the one ask once, as the look", () => {
		session("once", ({ lays, ends, rang }) => {
			lays(second(38));
			ends(`The look says the rest.\n\n${PICK}`, second(67));

			expect(rang()).toEqual([LOOK]);
		});
	});

	it("says nothing more however many runs end on that line", () => {
		session("again", ({ lays, ends, rang }) => {
			lays(second(38));
			ends(`The look says the rest.\n\n${PICK}`, second(67));
			ends(`A peer wrote; nothing changes.\n\n${PICK}`, second(120));
			ends(`A peer wrote again.\n\n${PICK}`, second(180));

			expect(rang()).toEqual([LOOK]);
		});
	});

	it("rides a look whose words he gives are its answer", () => {
		session("words", ({ lays, ends, rang }) => {
			lays(second(38), { choices: [], wants: { words: true } });
			ends(`The look says the rest.\n\n${PICK}`, second(67));

			expect(rang()).toEqual([LOOK]);
		});
	});

	it("takes a look laid again for this run's, whatever its record dates it", () => {
		session("relaid", ({ lays, ends, rang }) => {
			lays(second(38));
			ends("The look is up; I carry on.", second(67));
			lays(second(300), { at: new Date(second(38)).toISOString() });
			ends(`The look says the rest.\n\n${PICK}`, second(330));

			expect(rang()).toEqual([LOOK]);
		});
	});

	it("asks by its line again once he has answered the look", () => {
		session("answered", ({ lays, ends, picks, rang }) => {
			lays(second(38));
			ends(`The look says the rest.\n\n${PICK}`, second(67));
			const before = rang();
			expect(picks("Not Yet"), "his pick was refused").toBe(true);
			const picked = rang();
			ends(`You said not yet, and it still waits.\n\n${PICK}`, second(300));

			expect(before).toEqual([LOOK]);
			expect(picked).toEqual([LOOK]);
			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});
});

describe("a line a look carries", () => {
	const RODE = `The look says the rest.\n\n${PICK}`;

	it("asks at once where the look leaves unanswered and the session rests", () => {
		session("left", ({ lays, ends, leaves, rang }) => {
			lays(second(38));
			ends(RODE, second(67));
			leaves();

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("is left to the run under way as the look leaves in it", () => {
		session("left-running", ({ lays, ends, leaves, rang }) => {
			lays(second(38));
			ends(RODE, second(67));
			leaves(true);
			ends("Waiting: on the fix, which a peer builds.", second(120));

			expect(rang()).toEqual([LOOK]);
		});
	});

	it("rides no further than a run that ends otherwise", () => {
		session("otherwise", ({ lays, ends, rang }) => {
			lays(second(38));
			ends(RODE, second(67));
			ends("Waiting: on the fix, which a peer builds.", second(120));
			ends(`The fix is in.\n\n${PICK}`, second(180));

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("rides no further than a stopped run", () => {
		session("stopped-riding", ({ lays, ends, stops, rang }) => {
			lays(second(38));
			ends(RODE, second(67));
			stops(second(120));
			ends(`A peer wrote; nothing changes.\n\n${PICK}`, second(180));

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("rides no further than a line of his", () => {
		session("wrote", ({ lays, ends, writes, rang }) => {
			lays(second(38));
			ends(RODE, second(67));
			writes(second(100), false);
			ends(`A peer wrote; nothing changes.\n\n${PICK}`, second(130));

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("gives way to another line the next run ends on", () => {
		session("another", ({ lays, ends, rang }) => {
			lays(second(38));
			ends(RODE, second(67));
			ends(`Two machines hold it.\n\n${OTHER}`, second(120));

			expect(rang()).toEqual([LOOK, ask(OTHER)]);
		});
	});

	it("asks once after a reload, which kept nothing of it", () => {
		session("reloaded", ({ lays, ends, reloads, rang }) => {
			lays(second(38));
			ends(RODE, second(67));
			reloads(second(100));
			ends(`A peer wrote; nothing changes.\n\n${PICK}`, second(130));
			ends(`A peer wrote again.\n\n${PICK}`, second(180));

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});
});

describe("a line that asks him something a look does not", () => {
	it("stands as the question it already was when a later run lays a look", () => {
		session("stood", ({ lays, ends, rang, ended }) => {
			ends(`Two machines hold it.\n\n${OTHER}`, second(10));
			lays(second(38));
			ends(`A look is up for the pull request.\n\n${OTHER}`, second(67));

			expect(rang()).toEqual([ask(OTHER), LOOK]);
			expect(ended()).toEqual([]);
		});
	});

	it("takes the place of the question that stood, as before any look", () => {
		session("before", ({ lays, ends, rang }) => {
			ends(`Two machines hold it.\n\n${OTHER}`, second(10));
			lays(second(38));
			ends(`The look says the rest.\n\n${PICK}`, second(67));

			expect(rang()).toEqual([ask(OTHER), LOOK, ask(PICK)]);
		});
	});

	it("is said where the reply answers a line of his", () => {
		session("answers", ({ lays, ends, writes, rang }) => {
			writes(second(30));
			lays(second(38));
			ends(`It does this.\n\n${PICK}`, second(67));

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("is said beside a look a stopped run laid", () => {
		session("stopped", ({ lays, stops, ends, rang }) => {
			lays(second(38));
			stops(second(50));
			ends(`Two machines hold it.\n\n${OTHER}`, second(120));

			expect(rang()).toEqual([LOOK, ask(OTHER)]);
		});
	});

	it("is said beside a look laid in a run that ended with no words", () => {
		session("wordless", ({ lays, ends, rang }) => {
			lays(second(38));
			ends("", second(50));
			ends(`Two machines hold it.\n\n${OTHER}`, second(120));

			expect(rang()).toEqual([LOOK, ask(OTHER)]);
		});
	});

	it("is said beside a look a start raised again, dated later than now", () => {
		session("dated", ({ stood, ends, rang }) => {
			stood(second(5), second(3600));
			ends(`Two machines hold it.\n\n${OTHER}`, second(67));

			const asked = rang().filter((one) => one.startsWith("question"));
			expect(asked).toEqual([ask(OTHER)]);
		});
	});

	it("is said where his answer to a gate ended the look's want", () => {
		session("gated", ({ lays, gated, ends, rang }) => {
			lays(second(38));
			gated();
			ends(`Two machines hold it.\n\n${OTHER}`, second(67));

			expect(rang()).toEqual([LOOK, ask(OTHER)]);
		});
	});

	it("is said beside a look laid in an earlier run", () => {
		session("earlier", ({ lays, ends, rang }) => {
			lays(second(38));
			ends("The look is up; I carry on.", second(67));
			ends(`Two machines hold it.\n\n${OTHER}`, second(300));

			expect(rang()).toEqual([LOOK, ask(OTHER)]);
		});
	});

	it("is said beside a look that asks nothing back", () => {
		session("shown", ({ lays, ends, rang }) => {
			lays(second(38), { choices: [] });
			ends(`Two machines hold it.\n\n${OTHER}`, second(67));

			expect(rang()).toEqual([LOOK, ask(OTHER)]);
		});
	});

	it("is said where no look stands", () => {
		session("none", ({ ends, rang }) => {
			ends(`Two machines hold it.\n\n${OTHER}`, second(67));

			expect(rang()).toEqual([ask(OTHER)]);
		});
	});
});
