/**
 * A seat's asking of the launcher's own program where a start made
 * again begins its session: an answer is taken by a launcher's rule
 * and no looser, kept between looks, and asked off the thread where a
 * start would otherwise wait on the program.
 */

import { describe, expect, it } from "vitest";
import {
	askBegins,
	askBeginsOff,
	askedWithin,
	judgedAskingOff,
	type Ran,
} from "../../../../lib/internal/reload/begins-asked.ts";

const SESSION = "01a1af3c-26bc-7b80-990f-37848859ff67";

/** A program that ends as `ran`, saying how it was run. */
const program = (ran: Ran) => {
	const runs: { program: string; words: readonly string[] }[] = [];
	return {
		runs,
		asked: () =>
			askBegins(SESSION, (name, words) => {
				runs.push({ program: name, words });
				return ran;
			}),
	};
};

describe("what the launcher's program answers a seat of where its start begins", () => {
	it("is the folder it printed, asked as the launcher asks it", () => {
		const { runs, asked } = program({ status: 0, stdout: "/trees/a-tree\n" });

		expect(asked()).toBe("/trees/a-tree");
		expect(runs).toEqual([
			{ program: "pi-carry", words: ["begins", "--session", SESSION] },
		]);
	});

	it.each([
		["printed nothing", { status: 0, stdout: "" }],
		["printed a folder by no whole path", { status: 0, stdout: "trees/a\n" }],
		["printed two lines", { status: 0, stdout: "/trees/a\n/trees/b\n" }],
		["printed a line it didn't end", { status: 0, stdout: "/trees/a" }],
		[
			"said it was asked wrongly, as an older one does",
			{ status: 64, stdout: '{"kind":"failed","why":"Say what to carry."}\n' },
		],
		[
			"ended badly having printed a folder",
			{ status: 1, stdout: "/trees/a\n" },
		],
		["was stopped before it ended", { status: null, stdout: "/trees/a\n" }],
	])("is nothing where it %s", (_what, ran) => {
		expect(program(ran).asked()).toBeUndefined();
	});

	it("is nothing where it can't be run at all", () => {
		const asked = askBegins(SESSION, () => {
			throw new Error("spawn pi-carry ENOENT");
		});

		expect(asked).toBeUndefined();
	});

	it("is nothing where no such program is on this process's path", () => {
		const path = process.env.PATH;
		process.env.PATH = "/nowhere-that-is";
		try {
			expect(askBegins(SESSION)).toBeUndefined();
		} finally {
			process.env.PATH = path;
		}
	});
});

describe("the same question asked off the thread", () => {
	it("is answered the folder the program printed, asked as the launcher asks it", async () => {
		const runs: { program: string; words: readonly string[] }[] = [];

		const answered = await askBeginsOff(SESSION, async (name, words) => {
			runs.push({ program: name, words });
			return { status: 0, stdout: "/trees/a-tree\n" };
		});

		expect(answered).toBe("/trees/a-tree");
		expect(runs).toEqual([
			{ program: "pi-carry", words: ["begins", "--session", SESSION] },
		]);
	});

	it.each([
		["printed two lines", { status: 0, stdout: "/trees/a\n/trees/b\n" }],
		["ended badly having printed a folder", { status: 1, stdout: "/a\n" }],
		["was stopped before it ended", { status: null, stdout: "/a\n" }],
	])("is nothing where it %s", async (_what, ran) => {
		expect(await askBeginsOff(SESSION, async () => ran)).toBeUndefined();
	});

	it("is nothing where it can't be run at all", async () => {
		const answered = await askBeginsOff(SESSION, async () => {
			throw new Error("spawn pi-carry ENOENT");
		});

		expect(answered).toBeUndefined();
	});

	it("is nothing where no such program is on this process's path", async () => {
		const path = process.env.PATH;
		process.env.PATH = "/nowhere-that-is";
		try {
			expect(await askBeginsOff(SESSION)).toBeUndefined();
		} finally {
			process.env.PATH = path;
		}
	});
});

describe("a judgement that may put the question, with the program run off the thread", () => {
	/** Each ask off the thread, counted, answered `/begins/<session>`. */
	const counted = () => {
		const asked: string[] = [];
		return {
			asked,
			off: async (session: string) => {
				asked.push(session);
				return `/begins/${session}`;
			},
		};
	};

	it("starts no program where the judgement never puts the question", async () => {
		const { asked, off } = counted();

		const judged = await judgedAskingOff(() => "its record lies there", off);

		expect(judged).toBe("its record lies there");
		expect(asked).toEqual([]);
	});

	it("judges again with the answer once the program gave one, having asked it once", async () => {
		const { asked, off } = counted();

		const judged = await judgedAskingOff(
			(asks) => `begins in ${asks(SESSION) ?? "nowhere said"}`,
			off,
		);

		expect(judged).toBe(`begins in /begins/${SESSION}`);
		expect(asked).toEqual([SESSION]);
	});

	it("holds nothing while the program runs: the judgement's caller goes on", async () => {
		let answer: (folder: string | undefined) => void = () => {};
		const off = () =>
			new Promise<string | undefined>((resolve) => {
				answer = resolve;
			});
		let judged: string | undefined;

		void judgedAskingOff((asks) => asks(SESSION) ?? "unanswered", off).then(
			(said) => {
				judged = said;
			},
		);
		await Promise.resolve();
		const before = judged;
		answer("/trees/a-tree");
		await new Promise((done) => setImmediate(done));

		expect([before, judged]).toEqual([undefined, "/trees/a-tree"]);
	});

	it("takes a program's no answer as the judgement's own, asking no second time", async () => {
		const asked: string[] = [];

		const judged = await judgedAskingOff(
			(asks) => asks(SESSION) ?? "unanswered",
			async (session) => {
				asked.push(session);
				return undefined;
			},
			() => {
				throw new Error("asked on the thread");
			},
		);

		expect(judged).toBe("unanswered");
		expect(asked).toEqual([SESSION]);
	});

	it("asks on the thread only for a session the first judgement never named", async () => {
		const { asked, off } = counted();
		let judgements = 0;

		const judged = await judgedAskingOff(
			(asks) => {
				judgements += 1;
				return asks(judgements === 1 ? SESSION : "another-session");
			},
			off,
			(session) => `/on-the-thread/${session}`,
		);

		expect(judged).toBe("/on-the-thread/another-session");
		expect(asked).toEqual([SESSION]);
	});
});

describe("an answer kept between looks", () => {
	/** Asks counted, each answered with its own number. */
	const counted = () => {
		const clock = { at: 1_000 };
		let asks = 0;
		const kept = askedWithin(
			() => {
				asks += 1;
				return `/answer-${asks}`;
			},
			60_000,
			() => clock.at,
		);
		return { clock, kept, asks: () => asks };
	};

	it("is given again without asking, until its time is up", () => {
		const { clock, kept, asks } = counted();

		const first = kept(SESSION);
		clock.at += 59_999;
		const second = kept(SESSION);
		clock.at += 1;
		const third = kept(SESSION);

		expect([first, second, third]).toEqual([
			"/answer-1",
			"/answer-1",
			"/answer-2",
		]);
		expect(asks()).toBe(2);
	});

	it("is kept though it is no folder: an older program isn't asked at every look", () => {
		let asks = 0;
		const kept = askedWithin(
			() => {
				asks += 1;
				return undefined;
			},
			60_000,
			() => 1_000,
		);

		expect([kept(SESSION), kept(SESSION)]).toEqual([undefined, undefined]);
		expect(asks).toBe(1);
	});

	it("is never given for another session than it answered", () => {
		const { kept, asks } = counted();

		kept(SESSION);
		const other = kept("another-session");

		expect(other).toBe("/answer-2");
		expect(asks()).toBe(2);
	});
});
