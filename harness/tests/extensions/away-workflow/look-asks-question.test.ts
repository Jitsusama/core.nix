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
import { hearFromAway } from "../../../extensions/away-workflow/from-away.ts";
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
import { PERSON_ANSWERED } from "../../../lib/internal/priority/typed.ts";
import type { KeptWant } from "../../../lib/internal/session/kept-wants.ts";
import type { Took } from "../../../lib/internal/session/took.ts";
import {
	createOwnWants,
	forgetWants,
	onWants,
	SEEN,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { onLookLeft } from "../../../lib/mesh/looks/raised.ts";
import { lookAt } from "../mesh-workflow/support/looks.ts";

/** When the session's wants begin to be read, and each second after. */
const BEGAN = Date.parse("2026-12-14T17:59:00.000Z");
const second = (count: number) => BEGAN + count * 1000;

const PAGE = "https://example.test/pull/7";
const OTHER_PAGE = "https://example.test/pull/8";
const PICK = "Needs you: pick Go Ahead or Not Yet on the look";
const OTHER = "Needs you: say which of the two machines to keep";
const choices = [
	{ value: "go", label: "Go Ahead" },
	{ value: "wait", label: "Not Yet" },
];

beforeEach(() => {
	vi.useFakeTimers({ toFake: ["Date"], now: BEGAN });
	forgetWants();
});

afterEach(() => {
	vi.useRealTimers();
	forgetLookTeller();
	forgetLookEnder();
	forgetWants();
});

/**
 * A session of its own, its person not away, on a machine whose looks
 * are said as wants: what a launcher hears of it, a look raised, and
 * a run ended. Its wants are its own, forgotten before and after, and
 * its question is kept in `file`, which a park leaves standing;
 * `known` is whether anything says which session to keep it for.
 */
function session<T>(name: string, body: (at: Session) => T, known = true): T {
	const key = `look-asks-question-${name}`;
	return withSession(key, () => {
		const bus = createEventBus();
		const heard: WantEvent[] = [];
		onWants(bus, (want) => heard.push(want));
		let file: readonly KeptWant[] = [];
		let writable = true;
		let read = true;
		let runs = false;
		const ctx = {
			sessionManager: { getSessionId: () => key },
			isIdle: () => !runs,
		};
		/** A process's own copy of the session: its wants, and what it keeps. */
		const started = () => {
			forgetWants();
			const wants = sessionWants();
			wants.bind(bus);
			const kept = keptWants(createOwnWants(wants), {
				session: () => (known && read ? name : undefined),
				load: () => file,
				taken: () => undefined,
				save: (_session, standing) => {
					if (!writable) throw new Error("the state folder is full");
					file = [...standing];
				},
			});
			return { wants, kept, here: hereWants(kept) };
		};
		let now = started();
		// His answer to a look is said on the bus too, as the mesh says it.
		const deaf = hearFromAway(bus, {
			session: () => ctx as never,
			typed: () => undefined,
			here: { wrote: (...given) => now.here.wrote(...given) },
			withdraw: () => undefined,
		});
		const look = (
			at: number,
			page: string,
			over: Parameters<typeof lookAt>[1],
		) => lookAt(page, { at: new Date(at).toISOString(), choices, ...over });
		try {
			return body({
				lays: (at, over = {}, page = PAGE) => {
					vi.setSystemTime(at);
					runs = true;
					raiseLook(look(at, page, over), () => undefined, now.wants);
				},
				stood: (at, dated) => {
					vi.setSystemTime(at);
					raiseStanding([look(dated, PAGE, {})], () => undefined, now.wants);
				},
				ends: (text, at) => {
					vi.setSystemTime(at);
					runs = false;
					now.here.settled(ctx as never, text, at);
				},
				stops: (at) => {
					vi.setSystemTime(at);
					runs = false;
					now.here.passed(at);
				},
				writes: (at, awaited) => {
					now.here.wrote(at, awaited);
				},
				takesBack: () => now.kept.takeBack("question"),
				leaves: (running = false, page = PAGE) => {
					runs = running;
					lowerLook("page", page, now.wants);
				},
				answers: (page = PAGE) => {
					lowerLook("page", page, now.wants, undefined, true);
					bus.emit(PERSON_ANSWERED, { at: new Date().toISOString() });
				},
				unwritable: () => {
					writable = false;
				},
				gated: () => now.wants.end("approval"),
				reloads: (at) => {
					vi.setSystemTime(at);
					now = { ...now, here: hereWants(now.kept) };
				},
				wakes: (at, dated, early = false) => {
					vi.setSystemTime(at);
					now.wants.unbind(bus);
					runs = false;
					now = started();
					// A start raises those of its looks that stand: here one or none.
					const stand = dated === undefined ? [] : [look(dated, PAGE, {})];
					const raises = () => raiseStanding(stand, () => undefined, now.wants);
					read = !early;
					if (early) raises();
					read = true;
					now.here.restore();
					if (!early) raises();
				},
				picks: (label) => {
					const said = heard.filter((one) => one.kind === "approval").at(-1);
					if (!(said && "since" in said)) throw new Error("no look stands");
					const id = wantId("approval", said.since);
					return now.wants.answer?.(id, { value: label }, said.ask?.raised);
				},
				asksStill: () => now.here.asksStill(),
				kept: () => file,
				began: () =>
					heard.flatMap((one) =>
						one.kind === "question" && one.said !== null ? [one.since] : [],
					),
				rang: () =>
					heard.flatMap((one) =>
						one.said === null ? [] : [`${one.kind}: ${one.said}`],
					),
				ended: () =>
					heard.flatMap((one) => (one.said === null ? [one.kind] : [])),
			});
		} finally {
			deaf();
			now.wants.end("approval");
			now.wants.end("question");
			now.wants.unbind(bus);
		}
	});
}

interface Session {
	/** A run raises a look he can answer at `at`, at `page`, changed by `over`. */
	lays(at: number, over?: Parameters<typeof lookAt>[1], page?: string): void;
	/** A start at `at` raises again a look its record dates `dated`. */
	stood(at: number, dated: number): void;
	/** A run ends at `at` on `text`. */
	ends(text: string, at: number): void;
	/** A run is stopped at `at`, judged by nothing. */
	stops(at: number): void;
	/** He writes at `at`; `awaited` is whether a reply answers it. */
	writes(at: number, awaited?: boolean): void;
	/** The session takes its question back by its own word. */
	takesBack(): void;
	/** The look at `page` leaves unanswered, at rest or with a run `running`. */
	leaves(running?: boolean, page?: string): void;
	/**
	 * He answers the look at `page` by its id, away from its want: the
	 * look is lowered as answered, then his answer is said on the bus.
	 */
	answers(page?: string): void;
	/** The session's file can be written no more. */
	unwritable(): void;
	/** His answer to a gate ends every approval the session asks. */
	gated(): void;
	/** The harness is loaded again at `at`. */
	reloads(at: number): void;
	/**
	 * The session parks and wakes at `at` in a process of its own: what
	 * its file keeps is said again, and its looks that stand are raised
	 * again: one, where its record still stands dated `dated`. `early`
	 * has them raised before anything says which session's file to read.
	 */
	wakes(at: number, dated?: number, early?: boolean): void;
	/** He picks `label` on the look that stands. */
	picks(label: string): Took | undefined;
	/** Whether the session is told a question of its own still stands. */
	asksStill(): boolean;
	/** What the session's file keeps. */
	kept(): readonly KeptWant[];
	/** When each question said to the launcher began, in order. */
	began(): string[];
	/** Each want said to the launcher, in order: its kind and its line. */
	rang(): string[];
	/** Each kind that ended, in order. */
	ended(): string[];
}

const LOOK = "approval: Look: The room's page";
const ask = (line: string) => `question: ${line.slice("Needs you: ".length)}`;

describe("a run that raises a look he can answer and ends asking him", () => {
	it("says the one ask once, as the look", () => {
		session("once", ({ lays, ends, rang }) => {
			lays(second(38));
			ends(`The look says the rest.\n\n${PICK}`, second(67));

			expect(rang()).toEqual([LOOK]);
		});
	});

	// A reply that asked, judged as of when it ended once a later
	// reply of the same settling has raised a look (earlier-ask.test.ts).
	it("takes no look raised after the reply that asked had ended", () => {
		session("later-look", ({ lays, ends, rang }) => {
			lays(second(67));
			ends(`Two ways on.\n\n${OTHER}`, second(38));

			expect(rang()).toEqual([LOOK, ask(OTHER)]);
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

	it("takes a look whose answer is words he gives for the ask", () => {
		session("words", ({ lays, ends, rang }) => {
			lays(second(38), { choices: [], wants: { words: true } });
			ends(`The look says the rest.\n\n${PICK}`, second(67));

			expect(rang()).toEqual([LOOK]);
		});
	});

	it("keeps the question in the session's file, naming the look", () => {
		session("kept", ({ lays, ends, kept }) => {
			lays(second(38));
			ends(`The look says the rest.\n\n${PICK}`, second(67));

			expect(kept()).toEqual([
				expect.objectContaining({
					kind: "question",
					said: PICK.slice("Needs you: ".length),
					look: { kind: "page", target: PAGE },
				}),
			]);
		});
	});

	it("tells the session its ask still stands", () => {
		session("still", ({ lays, ends, asksStill }) => {
			lays(second(38));
			ends(`The look says the rest.\n\n${PICK}`, second(67));

			expect(asksStill(), "the ask the look makes stands").toBe(true);
		});
	});

	it("says the line beside a look said again in place, which rang nothing", () => {
		session("relaid", ({ lays, ends, rang }) => {
			lays(second(38));
			ends("The look is up; I carry on.", second(67));
			lays(second(300), { at: new Date(second(38)).toISOString() });
			ends(`The look says the rest.\n\n${PICK}`, second(330));

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("asks by its line again once he has answered the look", () => {
		session("answered", ({ lays, ends, picks, rang, kept }) => {
			lays(second(38));
			ends(`The look says the rest.\n\n${PICK}`, second(67));
			const before = rang();
			expect(picks("Not Yet"), "his pick was refused").toBe(true);
			const picked = rang();
			const after = kept();
			ends(`You said not yet, and it still waits.\n\n${PICK}`, second(300));

			expect(before).toEqual([LOOK]);
			expect(picked).toEqual([LOOK]);
			expect(after).toEqual([]);
			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});
});

describe("a question a look asks", () => {
	const ASKED = `The look says the rest.\n\n${PICK}`;
	const PLAIN = "A peer wrote; I told it where the page is.";

	it("is said at once where the look leaves unanswered and the session rests", () => {
		session("left", ({ lays, ends, leaves, rang, kept }) => {
			lays(second(38));
			ends(ASKED, second(67));
			leaves();

			expect(rang()).toEqual([LOOK, ask(PICK)]);
			expect(kept().map((one) => one.look)).toEqual([undefined]);
		});
	});

	it("is said as the run under way ends, where the look left in it", () => {
		session("left-running", ({ lays, ends, leaves, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			leaves(true);
			const during = rang();
			ends(PLAIN, second(120));

			expect(during).toEqual([LOOK]);
			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("is said as the run under way is stopped, where the look left in it", () => {
		session("left-stopped", ({ lays, ends, leaves, stops, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			leaves(true);
			stops(second(120));

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("is said by nothing once the run the look left in took it back", () => {
		session("left-taken-back", ({ lays, ends, leaves, takesBack, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			leaves(true);
			takesBack();
			ends("Waiting: on the fix, which a peer builds.", second(120));

			expect(rang()).toEqual([LOOK]);
		});
	});

	it("stands through a run that ends unmarked", () => {
		session("unmarked", ({ lays, ends, leaves, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			ends(PLAIN, second(120));
			ends(`A peer wrote again.\n\n${PICK}`, second(180));
			const stood = rang();
			leaves();

			expect(stood).toEqual([LOOK]);
			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("stands through a stopped run", () => {
		session("stopped-asking", ({ lays, ends, stops, leaves, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			stops(second(120));
			ends(`A peer wrote; nothing changes.\n\n${PICK}`, second(180));
			const stood = rang();
			leaves();

			expect(stood).toEqual([LOOK]);
			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("stands through a reload", () => {
		session("reloaded", ({ lays, ends, reloads, leaves, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			reloads(second(100));
			ends(`A peer wrote; nothing changes.\n\n${PICK}`, second(130));
			const stood = rang();
			leaves();

			expect(stood).toEqual([LOOK]);
			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("stands through a park, the look raised again as the session wakes", () => {
		session("parked", ({ lays, ends, wakes, leaves, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			wakes(second(600), second(38));
			const woke = rang();
			leaves();

			expect(woke).toEqual([LOOK, LOOK]);
			expect(rang()).toEqual([LOOK, LOOK, ask(PICK)]);
		});
	});

	it("is said as the session wakes where the look went while it was parked", () => {
		session("parked-gone", ({ lays, ends, wakes, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			wakes(second(600));

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("is said as it wakes though its looks were raised before its file was read", () => {
		session("parked-gone-early", ({ lays, ends, wakes, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			wakes(second(600), undefined, true);

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("is said from when it was kept, so its file and its want say one start", () => {
		session("left-dated", ({ lays, ends, leaves, began, kept }) => {
			const at = new Date(second(67)).toISOString();
			lays(second(38));
			ends(ASKED, second(67));
			vi.setSystemTime(second(100));
			leaves();

			expect(began()).toEqual([at]);
			expect(kept().map((one) => one.since)).toEqual([at]);
		});
	});

	it("keeps the words of the reply that first said it, whatever run ends on it", () => {
		session("first-words", ({ lays, ends, kept }) => {
			lays(second(38));
			ends(ASKED, second(67));
			ends(`A peer wrote again.\n\n${PICK}`, second(120));

			expect(kept().map((one) => one.asked)).toEqual([
				expect.stringContaining("The look says the rest."),
			]);
		});
	});

	it("is kept by the newest of the looks a run lays, the one his list shows", () => {
		session("newest", ({ lays, ends, kept }) => {
			lays(second(38), {}, OTHER_PAGE);
			lays(second(40));
			ends(ASKED, second(67));

			expect(kept().map((one) => one.look?.target)).toEqual([PAGE]);
		});
	});

	it("is said beside the look where its file can't be written", () => {
		session("unwritten", ({ unwritable, lays, ends, rang }) => {
			unwritable();
			lays(second(38));
			ends(ASKED, second(67));

			expect(rang()).toEqual([LOOK, ask(PICK)]);
		});
	});

	it("is said where he only saw a look laid in its look's place", () => {
		session("only-seen", ({ lays, ends, picks, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			lays(second(100), { choices: [] });
			picks(SEEN);
			ends(PLAIN, second(130));

			expect(rang()).toContain(ask(PICK));
		});
	});

	it("ends with a line of his", () => {
		session("wrote", ({ lays, ends, writes, leaves, rang, kept }) => {
			lays(second(38));
			ends(ASKED, second(67));
			writes(second(100), false);
			const after = kept();
			leaves();

			expect(after).toEqual([]);
			expect(rang()).toEqual([LOOK]);
		});
	});

	it("gives way to another line the next run ends on", () => {
		session("another", ({ lays, ends, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			ends(`Two machines hold it.\n\n${OTHER}`, second(120));

			expect(rang()).toEqual([LOOK, ask(OTHER)]);
		});
	});

	it("waits on its own look, whichever other look leaves", () => {
		session("two-looks", ({ lays, ends, leaves, rang }) => {
			lays(second(10), {}, OTHER_PAGE);
			ends("A look is up for the other page.", second(20));
			lays(second(38));
			ends(ASKED, second(67));
			leaves(false, OTHER_PAGE);
			const other = rang();
			leaves();

			expect(other).toEqual([LOOK, LOOK]);
			expect(rang()).toEqual([LOOK, LOOK, ask(PICK)]);
		});
	});

	it("is said where its own look leaves, though another stands", () => {
		session("own-look", ({ lays, ends, leaves, rang }) => {
			lays(second(10), {}, OTHER_PAGE);
			ends("A look is up for the other page.", second(20));
			lays(second(38));
			ends(ASKED, second(67));
			leaves();

			// The other look's want is said in its place, then the ask.
			expect(rang()).toEqual([LOOK, LOOK, LOOK, ask(PICK)]);
		});
	});

	it("is said beside the look where no session is known to keep it for", () => {
		session(
			"unknown",
			({ lays, ends, rang }) => {
				lays(second(38));
				ends(ASKED, second(67));

				expect(rang()).toEqual([LOOK, ask(PICK)]);
			},
			false,
		);
	});

	it("stays unsaid where another look is raised in its look's place", () => {
		session("replaced", ({ lays, ends, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			lays(second(100), { choices: [{ value: "now", label: "Now" }] });
			ends(PLAIN, second(130));

			expect(rang()).toEqual([LOOK, LOOK]);
		});
	});

	it("ends with his answer to its look, given away from the look's want", () => {
		session("steered", ({ lays, ends, answers, rang, kept }) => {
			lays(second(38));
			ends(ASKED, second(67));
			answers();

			expect(kept()).toEqual([]);
			expect(rang()).toEqual([LOOK]);
		});
	});

	it("stands where his answer is to another look", () => {
		session("steered-other", ({ lays, ends, answers, leaves, rang }) => {
			lays(second(10), {}, OTHER_PAGE);
			ends("A look is up for the other page.", second(20));
			lays(second(38));
			ends(ASKED, second(67));
			answers(OTHER_PAGE);
			const other = rang();
			leaves();

			expect(other).toEqual([LOOK, LOOK]);
			expect(rang()).toEqual([LOOK, LOOK, ask(PICK)]);
		});
	});

	it("stays unsaid where a load that judged no run sees its look replaced", () => {
		session("replaced-reloaded", ({ lays, ends, reloads, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			reloads(second(90));
			lays(second(100), { choices: [{ value: "now", label: "Now" }] });

			expect(rang()).toEqual([LOOK, LOOK]);
		});
	});

	it("costs a look nothing where what hears it leave throws", () => {
		session("throws", ({ lays, ends, rang }) => {
			lays(second(38));
			ends(ASKED, second(67));
			onLookLeft(sessionWants(), () => {
				throw new Error("a context a reload replaced");
			});
			const again = () =>
				lays(second(100), { choices: [{ value: "now", label: "Now" }] });

			expect(again).not.toThrow();
			expect(rang()).toEqual([LOOK, LOOK]);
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

	it("is said beside a look a start raised again, dated before now", () => {
		session("dated-before", ({ stood, ends, rang }) => {
			stood(second(5), second(3));
			ends(`Two machines hold it.\n\n${OTHER}`, second(67));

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
