/**
 * One plain yes the person types in a session's window does the act
 * that session holds for their word, or the reply to it says the one
 * thing still holding the act.
 *
 * On 18 December the person typed yes four times to a merge a session
 * held for their word, and nothing took it. The merge was held at
 * 16:26; the session's harness began again at 16:56, and a row raised
 * again by a start took its answer on its row alone; they typed yes
 * at 17:19:07, into the run at 17:19:10 and 17:19:50, and at
 * 17:21:13; and each of three merges tried after was refused in
 * words that still called a typed yes their word, written from
 * whether a window stood as they were written. So a yes takes the
 * row that stands, however it came to stand, and a refusal says a
 * typed yes does the act only where one typed then would.
 *
 * What a yes grants is what was asked of them there: the first act
 * held alone, and none where the session has asked them another
 * thing since. A yes that takes nothing is answered in the reply to
 * it, and the refusal that follows sends its session to the
 * person's steward and not back to them.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { describe, expect, it, vi } from "vitest";
import { noteWanted } from "../../../../lib/guardian/wanted.ts";
import { SESSION_WANTS } from "../../../../lib/internal/session/wants.ts";
import { REFUSED, session, told, WINDOW } from "../../support/asked-review.ts";
import {
	aHomeEachCase,
	processEnds,
	rowsHeard,
} from "../../support/held-rows.ts";
import { HEADLESS } from "../../support/review-extension.ts";

aHomeEachCase("typed-yes-row-");

const MERGE = { action: "merge", person: "The bar keeps its branch." } as const;
const EDIT = { action: "edit", title: "Teach It" } as const;
const HOUR = 60 * 60 * 1000;

/** The entry a typed yes that met an act held leaves in its session's log. */
const ENTRY = "held-act-typed-yes";
/** What tells a session of it, in the run their line begins. */
const TOLD = "held-act-typed-yes-told";

const A_YES_DOES = "A plain yes typed in this session's window is their word";
const NO_YES_READ = "A yes typed to this session is not read";
const TO_THE_STEWARD =
	"put the act, the change, its head and the time of their line to the person's steward as a question";

/**
 * A session over morgan's changes whose process has just begun, with
 * `window` or with none: what it is offered, what it hears typed at
 * its window, the runs it begins and ends, and what it asks them.
 */
const begun = async (pulls: number[], window: object = WINDOW) => {
	const made = session(pulls);
	const rows = rowsHeard();
	const on = (name: string, event: object = {}) =>
		made.stub.lifecycle.get(name)?.({ type: name, ...event }, window);
	await on("session_start", { reason: "startup" });
	const offer = (pull: number, params: object, ctx: object = window) =>
		made.call("review_offer", pull, params, ctx);
	const yes = (line = "yes", into = false) =>
		made.stub.lifecycle.get("input")?.(
			{
				type: "input",
				text: line,
				source: "interactive",
				...(into ? { streamingBehavior: "steer" } : {}),
			},
			WINDOW,
		);
	/** A run of the session's, in which it does `does` and then replies. */
	const runs = async (does: () => Promise<unknown> = async () => {}) => {
		on("agent_start");
		await does();
		on("agent_end", {
			messages: [
				{
					role: "assistant",
					stopReason: "stop",
					content: [{ type: "text", text: "Said." }],
				},
			],
		});
	};
	/** The session asks the person `said`, as a reply's last line does. */
	const asks = (said: string) =>
		made.stub.pi.events.emit(SESSION_WANTS, {
			kind: "question",
			since: new Date().toISOString(),
			said,
		});
	const entries = () =>
		made.stub.entries
			.filter((entry) => entry.customType === ENTRY)
			.map((entry) => entry.data);
	const tellings = () =>
		made.stub.sent
			.filter((sent) => sent.customType === TOLD)
			.map((sent) => String(sent.content));
	return { ...made, ...rows, offer, yes, runs, asks, entries, tellings };
};

describe("the sequence of 18 December: held, the process begun again, a yes typed after", () => {
	it("takes the merge at the first yes, typed in a window on a session that held it with none", async () => {
		const first = await begun([81], HEADLESS);
		expect(await first.offer(81, { ...MERGE })).toMatch(REFUSED);
		const was = first.row();
		processEnds();
		const { row, yes, offer } = await begun([81], HEADLESS);
		expect(row(), "the start raised another row").toEqual(was);

		yes();

		expect(told).toEqual(["Your yes takes: merging Harbour/wharf#81."]);
		expect(row(), "its row stood on, answered").toBeUndefined();
		expect(await offer(81, { ...MERGE }, WINDOW)).not.toContain(
			"wrote this change",
		);
	});

	it("takes it at the first of four, the two typed into the run and the fourth leaving it taken", async () => {
		const first = await begun([82]);
		await first.offer(82, { ...MERGE });
		processEnds();
		const { yes, runs, offer } = await begun([82]);

		yes();
		yes("yes", true);
		yes("yes", true);
		await runs();
		yes();

		expect(told.filter((line) => line.startsWith("Your yes takes"))).toEqual([
			"Your yes takes: merging Harbour/wharf#82.",
		]);
		expect(await offer(82, { ...MERGE })).not.toContain("wrote this change");
	});

	it("takes on a yes typed into a run under way as on one that begins a run", async () => {
		const first = await begun([83]);
		await first.offer(83, { ...MERGE });
		processEnds();
		const { yes, offer } = await begun([83]);

		yes("yes", true);

		expect(told).toContain("Your yes takes: merging Harbour/wharf#83.");
		expect(await offer(83, { ...MERGE })).not.toContain("wrote this change");
	});

	it("leaves the row standing through a line typed after the start that is no yes", async () => {
		const first = await begun([84]);
		await first.offer(84, { ...MERGE });
		const was = first.row();
		processEnds();
		const { row, yes } = await begun([84]);

		yes("where does this stand?");

		expect(row()).toEqual(was);
	});

	it("takes it where a run after the start told them of the hold again and named no change", async () => {
		const first = await begun([104]);
		await first.offer(104, { ...MERGE });
		processEnds();
		const { yes, runs, asks } = await begun([104]);
		yes("where does this stand?");
		await runs(async () => asks("Needs you: your word for the merge."));

		yes();

		expect(told.at(-1)).toBe("Your yes takes: merging Harbour/wharf#104.");
	});

	it("keeps an act they left on its row before the start as left, through a yes typed after it", async () => {
		const first = await begun([105]);
		await first.offer(105, { ...MERGE });
		expect(first.picks("Leave It"), "their Leave It is on its row").toBe(true);
		processEnds();
		const { yes, offer, row } = await begun([105]);
		const before = told.length;

		yes();

		expect(await offer(105, { ...MERGE })).toContain(
			"The person left it undone on its row",
		);
		expect(row(), "a row rose for what they left").toBeUndefined();
		expect(
			told.slice(before).filter((line) => line.startsWith("Held for")),
		).toEqual([]);
	});
});

describe("a refusal that holds an act for the person's word", () => {
	it("says a typed yes does it after a start where a window stands, and one typed then does", async () => {
		const first = await begun([85]);
		await first.offer(85, { ...MERGE });
		processEnds();
		const { yes, offer } = await begun([85]);

		const refused = await offer(85, { ...MERGE });
		yes();

		expect(refused).toContain(A_YES_DOES);
		expect(await offer(85, { ...MERGE })).not.toContain("wrote this change");
	});

	it("says its row is the one road, and that a typed yes is not read, where no window stands", async () => {
		const { offer } = await begun([86], HEADLESS);

		const refused = await offer(86, { ...MERGE });

		expect(refused).toContain("on a row in their launcher");
		expect(refused).toContain(NO_YES_READ);
		expect(refused).not.toContain(A_YES_DOES);
	});

	it("says which act a yes takes first where this one is held behind another", async () => {
		const { offer } = await begun([87]);
		await offer(87, { ...MERGE });

		const refused = await offer(87, { ...EDIT });

		expect(refused).toContain(
			"A plain yes typed in this session's window takes one act, the one held first, which is merging Harbour/wharf#87",
		);
		expect(told.at(-1)).toContain(
			"Held for your word: an edit of Harbour/wharf#87. A yes here does first what is held before it, merging Harbour/wharf#87; the next yes does this",
		);
	});

	it("says how many are held before this one where more than one is", async () => {
		const { offer } = await begun([106, 107, 108]);
		await offer(106, { ...MERGE });
		await offer(107, { ...MERGE });

		const refused = await offer(108, { ...MERGE });

		expect(refused).toContain(
			"the one held first, which is merging Harbour/wharf#106: this one waits behind the 2 held before it",
		);
		expect(told.at(-1)).toBe(
			"Held for your word: merging Harbour/wharf#108. A yes here does first what is held before it, merging Harbour/wharf#106; the yes after the 2 held before it does this.",
		);
	});

	it("says a yes does this one where the act held before it has waited past twelve hours, and one typed then does", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		const { offer, yes } = await begun([98, 99]);
		await offer(98, { ...MERGE });
		vi.setSystemTime(Date.now() + 12 * HOUR + 1);

		const refused = await offer(99, { ...MERGE });
		yes();

		expect(refused).toContain(A_YES_DOES);
		expect(told.at(-1)).toBe(
			"Your yes takes: merging Harbour/wharf#99. 1 more act still waits on your word.",
		);
	});
});

describe("a yes typed where several acts are held", () => {
	it("takes the first held alone, and says how many still wait", async () => {
		const { offer, yes, row } = await begun([88]);
		await offer(88, { ...MERGE });
		await offer(88, { ...EDIT });

		yes();

		expect(told.at(-1)).toBe(
			"Your yes takes: merging Harbour/wharf#88. 1 more act still waits on your word.",
		);
		expect(await offer(88, { ...MERGE })).not.toContain("wrote this change");
		expect(row()?.said).toBe("Held for your word: an edit of Harbour/wharf#88");
		expect(await offer(88, { ...EDIT })).toMatch(REFUSED);
	});

	it("takes the next on the next yes", async () => {
		const { offer, yes } = await begun([89]);
		await offer(89, { ...MERGE });
		await offer(89, { ...EDIT });
		yes();

		yes();

		expect(told.at(-1)).toBe("Your yes takes: an edit of Harbour/wharf#89.");
		expect(await offer(89, { ...EDIT })).not.toContain("wrote this change");
	});

	it("tells the session which one act their yes is for, and to try no other on it", async () => {
		const { offer, yes, tellings } = await begun([90]);
		await offer(90, { ...MERGE });
		await offer(90, { ...EDIT });

		yes();

		expect(tellings()).toEqual([
			"The person typed a plain yes in this session's window, and the harness read it as their word for merging Harbour/wharf#90, for that one act and nothing else: do it now, by the same call as before. 1 more act held for their word still waits, on a yes of its own: try none on this one.",
		]);
	});
});

describe("a yes typed after the session asked the person another thing", () => {
	it("answers that ask and takes no held act: the row stands, and the reply is to say where its answer is", async () => {
		const { offer, yes, runs, asks, row, tellings } = await begun([91]);
		await runs(() => offer(91, { ...MERGE }));
		const was = row();
		await runs(async () => asks("Needs you: shall I post the summary?"));

		yes();

		expect(told.filter((line) => line.startsWith("Your yes"))).toEqual([]);
		expect(row()).toEqual(was);
		expect(tellings()).toEqual([
			"The person typed a plain yes in this session's window. The harness read it as their answer to what this session asked them after it held merging Harbour/wharf#91 (\"Needs you: shall I post the summary?\"), and as their word for no held act. Say in one sentence of this reply that merging Harbour/wharf#91 still waits on their word, and that its answer is on its row in their launcher. Don't try it on this yes.",
		]);
		expect(await offer(91, { ...MERGE })).toMatch(REFUSED);
	});

	it("takes the act where the ask was laid by the run that was refused it, which is the telling of the hold", async () => {
		const { offer, yes, runs, asks } = await begun([92]);
		await runs(async () => {
			await offer(92, { ...MERGE });
			asks("Needs you: your word for the merge.");
		});

		yes();

		expect(told.at(-1)).toBe("Your yes takes: merging Harbour/wharf#92.");
	});

	it("tells the session, where it took the act while an ask stood, that their yes answers nothing else it asked", async () => {
		const { offer, yes, runs, asks, tellings } = await begun([109]);
		await runs(async () => {
			await offer(109, { ...MERGE });
			asks("Needs you: shall I drop the old branches?");
		});

		yes();

		expect(tellings().at(-1)).toContain(
			"It answers nothing else this session asked them: what else it asked still waits on an answer of its own.",
		);
	});

	it("takes the act where the telling is said again in a later run, once another ask over it is lowered", async () => {
		const { offer, yes, runs, asks } = await begun([110]);
		await runs(async () => {
			await offer(110, { ...MERGE });
			asks("Needs you: your word for the merge.");
		});
		await runs(async () => {
			asks("Which colour shall the bar be?");
			asks("Needs you: your word for the merge.");
		});

		yes();

		expect(told.at(-1)).toBe("Your yes takes: merging Harbour/wharf#110.");
	});

	it("leaves the row standing where a later run's ask holds the bare number and asks another thing", async () => {
		const { offer, yes, runs, asks, row } = await begun([16]);
		await runs(() => offer(16, { ...MERGE }));
		const was = row();
		await runs(async () =>
			asks("Needs you: shall I post the summary at 16:00?"),
		);

		yes();

		expect(told.filter((line) => line.startsWith("Your yes"))).toEqual([]);
		expect(row()).toEqual(was);
	});

	it("takes an act whose refusal this hearing never heard, as a close another tool holds, whatever was asked since", async () => {
		const { yes, runs, asks } = await begun([111]);
		await runs(async () => {
			noteWanted(
				WINDOW as unknown as ExtensionContext,
				"seal:calm-water",
				"autolysing the hypha Calm Water",
				Date.now(),
				{ yes: "Autolyse Calm Water", typed: true },
			);
			asks("Needs you: your word to autolyse Calm Water.");
		});

		yes();

		expect(told.at(-1)).toBe(
			"Your yes takes: autolysing the hypha Calm Water.",
		);
	});

	it("takes the act where a later run's ask names the change it is held of", async () => {
		const { offer, yes, runs, asks } = await begun([93]);
		await runs(() => offer(93, { ...MERGE }));
		await runs(async () => asks("Needs you: a yes to merge #93."));

		yes();

		expect(told.at(-1)).toBe("Your yes takes: merging Harbour/wharf#93.");
	});

	it("takes the act once that ask is over", async () => {
		const { offer, yes, runs, asks, stub } = await begun([94]);
		await runs(() => offer(94, { ...MERGE }));
		await runs(async () => asks("Needs you: shall I post the summary?"));
		stub.pi.events.emit(SESSION_WANTS, { kind: "question", said: null });

		yes();

		expect(told.at(-1)).toBe("Your yes takes: merging Harbour/wharf#94.");
	});

	it("says in the refusal that follows that the act waits on its row, and sends nobody to the steward", async () => {
		const { offer, yes, runs, asks } = await begun([95]);
		await runs(() => offer(95, { ...MERGE }));
		await runs(async () => asks("Needs you: shall I post the summary?"));
		yes();

		const refused = await offer(95, { ...MERGE });

		expect(refused).toContain(
			"was read as their answer to what this session asked them after it held this",
		);
		expect(refused).toContain("the answer on its row is the road");
		expect(refused).not.toContain(TO_THE_STEWARD);
	});
});

describe("a typed yes that an act held cannot take", () => {
	it("leaves a row past twelve hours standing, and tells the session what holds it and the road", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		const { offer, yes, row, tellings } = await begun([96]);
		await offer(96, { ...MERGE });
		const was = row();
		vi.setSystemTime(Date.now() + 12 * HOUR + 1);

		yes();

		expect(row()).toEqual(was);
		expect(told.filter((line) => line.startsWith("Your yes"))).toEqual([]);
		expect(tellings()).toEqual([
			"The person typed a plain yes in this session's window while merging Harbour/wharf#96 was held for their word, and it takes nothing: it has waited more than twelve hours, past which only the answer on its row takes it. Tell them so once, in this reply: what holds it, and that the answer on its row in their launcher is the road. Don't try it on this yes.",
		]);
	});

	it("is told as one they left on its row, where they had", async () => {
		const { offer, yes, picks, tellings } = await begun([97]);
		await offer(97, { ...MERGE });
		expect(picks("Leave It"), "their Leave It is on its row").toBe(true);

		yes();

		expect(tellings()).toEqual([
			"The person typed a plain yes in this session's window while merging Harbour/wharf#97 was held for their word, and it takes nothing: they had left it undone on its row, and a typed yes does not take that answer back. Tell them so once, in this reply: what holds it, and that a line of theirs that asks for it is the road. Don't try it on this yes.",
		]);
	});

	it("says an act they left as left in the refusal that follows, naming no steward and laying nothing", async () => {
		const { offer, yes, picks, row } = await begun([115]);
		await offer(115, { ...MERGE });
		expect(picks("Leave It"), "their Leave It is on its row").toBe(true);
		yes();
		const before = told.length;

		const refused = await offer(115, { ...MERGE });

		expect(refused).toMatch(REFUSED);
		expect(refused).toContain("The person left it undone on its row");
		expect(refused).not.toContain(TO_THE_STEWARD);
		expect(refused).not.toContain("a plain yes the person typed");
		expect(row(), "a row rose for what they left").toBeUndefined();
		expect(told, "they were told of it anew").toHaveLength(before);
	});

	it("sends the session to the person's steward in the refusal that follows, and lays no row", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		const { offer, yes, row } = await begun([98]);
		await offer(98, { ...MERGE });
		const was = row();
		vi.setSystemTime(Date.now() + 12 * HOUR + 1);
		yes();
		const before = told.length;

		const refused = await offer(98, { ...MERGE });

		expect(refused).toMatch(REFUSED);
		expect(refused).toContain(
			"Don't try it again against this refusal, ask the person nothing more and lay no row for it",
		);
		expect(refused).toContain(TO_THE_STEWARD);
		expect(row(), "a row was laid anew").toEqual(was);
		expect(told, "they were told of it anew").toHaveLength(before);
	});

	it("sends it there too once a yes that took it stands no longer", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		const { offer, yes, row } = await begun([99]);
		await offer(99, { ...MERGE });
		yes();
		vi.setSystemTime(Date.now() + HOUR / 2 + 1);

		const refused = await offer(99, { ...MERGE });

		expect(refused).toContain("it stands no longer");
		expect(refused).toContain(TO_THE_STEWARD);
		expect(row(), "a row was laid for a yes they gave").toBeUndefined();
	});

	it("says so once: a try after that refusal is held as any other, and a yes then takes it", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		const { offer, yes } = await begun([112]);
		await offer(112, { ...MERGE });
		yes();
		vi.setSystemTime(Date.now() + HOUR / 2 + 1);
		await offer(112, { ...MERGE });

		const refused = await offer(112, { ...MERGE });
		yes();

		expect(refused).toContain(A_YES_DOES);
		expect(refused).not.toContain(TO_THE_STEWARD);
		expect(told.at(-1)).toBe("Your yes takes: merging Harbour/wharf#112.");
	});

	it("asks them anew once a line of theirs has ended that yes", async () => {
		const { offer, yes, row } = await begun([100]);
		await offer(100, { ...MERGE });
		yes();
		yes("now read me last night's logs");

		const refused = await offer(100, { ...MERGE });

		expect(refused).toContain(A_YES_DOES);
		expect(refused).not.toContain(TO_THE_STEWARD);
		expect(row()?.said).toBe("Held for your word: merging Harbour/wharf#100");
	});
});

describe("the entry a typed yes leaves in its session's log", () => {
	it("says the act it took, when the act was held and how many still wait", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		vi.setSystemTime(Date.UTC(2031, 2, 1, 16, 26, 36));
		const { offer, yes, entries } = await begun([101]);
		await offer(101, { ...MERGE });
		await offer(101, { ...EDIT });
		vi.setSystemTime(Date.UTC(2031, 2, 1, 17, 19, 7));

		yes("Yes");

		expect(entries()).toEqual([
			{
				line: "Yes",
				at: "2031-03-01T17:19:07.000Z",
				did: "took",
				act: "merge:https://github.com/harbour/wharf/pull/101",
				what: "merging Harbour/wharf#101",
				held: "2031-03-01T16:26:36.000Z",
				waits: 1,
			},
		]);
	});

	it("says the ask it answered where it took no act", async () => {
		const { offer, yes, runs, asks, entries } = await begun([102]);
		await runs(() => offer(102, { ...MERGE }));
		await runs(async () => asks("Needs you: shall I post the summary?"));

		yes();

		expect(entries()).toMatchObject([
			{
				did: "answered-another-ask",
				act: "merge:https://github.com/harbour/wharf/pull/102",
				asked: "Needs you: shall I post the summary?",
			},
		]);
	});

	it("says why where the act could not be taken", async () => {
		vi.useFakeTimers({ toFake: ["Date"] });
		const { offer, yes, entries } = await begun([103]);
		await offer(103, { ...MERGE });
		vi.setSystemTime(Date.now() + 12 * HOUR + 1);

		yes();

		expect(entries()).toMatchObject([
			{ did: "refused", why: "past-twelve-hours" },
		]);
	});

	it("is left by no yes typed where nothing is held, and by no other line", async () => {
		const { offer, yes, entries } = await begun([104]);
		yes();
		await offer(104, { ...MERGE });

		yes("where does this stand?");

		expect(entries()).toEqual([]);
	});
});
