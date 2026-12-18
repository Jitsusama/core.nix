/**
 * The person's answer from away, held in memory as a run begins, is
 * given back to its inbox where the seat ends or pi takes no more, so
 * the seat that follows takes it once: their words to an ask of no
 * choices, and their answer to a look. Until this both went to a log
 * entry alone and reached no session. They go back as a talk, since an
 * answer written again would be read against an ask already ended and
 * a look already answered, and one no node vouches for is not taken at
 * all (answer-back.ts).
 */
import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it } from "vitest";
import { STEER_UNVOUCHED } from "../../../extensions/mesh-workflow/delivery.ts";
import { heardWant } from "../../../extensions/mesh-workflow/peer/bus.ts";
import {
	GIVEN_BACK_ENTRY,
	PI_GONE,
	SEAT_ENDED,
	UNHANDED_ENTRY,
} from "../../../extensions/mesh-workflow/peer/steer-handed.ts";
import { EARLIER_ENTRY } from "../../../extensions/mesh-workflow/steer.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import {
	PERSON_TALKED,
	talkedAt,
} from "../../../lib/internal/priority/typed.ts";
import {
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";
import {
	type Look,
	looksIn,
	type Pointing,
	pointAt,
} from "../../../lib/mesh/looks/looks.ts";
import { giveSteer, inboxOf } from "../../../lib/mesh/steer.ts";
import {
	isOthersSteerText,
	isPageLine,
} from "../../../lib/mesh/steer-whose.ts";
import {
	ANSWERED,
	ASK,
	closingAsk,
	SESSION,
	useOwnWords,
	WORDS,
} from "./support/own-words.ts";
import { ADDRESS, type Seat, steeredPi } from "./support/pi-takes.ts";

useOwnWords();

let seats: ReturnType<typeof steeredPi>[] = [];
let folders: string[] = [];
afterEach(() => {
	for (const seat of seats) {
		seat.stop();
		rmSync(seat.root, { recursive: true, force: true });
	}
	for (const folder of folders)
		rmSync(folder, { recursive: true, force: true });
	seats = [];
	folders = [];
});

/** A seat of the session, at rest on a pi that takes words as pi does. */
function seatOf(over: Seat = {}) {
	const seat = steeredPi({ session: SESSION, ...over });
	seats.push(seat);
	return seat;
}

/**
 * The seat that follows `before` on its inboxes: a process of its
 * own, so it holds none of the wants the one before it said.
 */
function seatAfter(before: ReturnType<typeof steeredPi>, over: Seat = {}) {
	withSession(SESSION, () => forgetWants());
	return seatOf({ root: before.root, ...over });
}

/** What the session's wants say from here on, kept by `seat` as its bus has it. */
function hearing(seat: ReturnType<typeof steeredPi>): WantEvent[] {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => {
		heardWant(seat.m, want);
		heard.push(want);
	});
	withSession(SESSION, () => sessionWants().bind(bus));
	return heard;
}

/** The id the launcher keeps his answer under. */
const TALK = "said-9-back";

/** Whose answer it is and when, as the node that relayed it says. */
const HIS = { from: "joel", at: ANSWERED, id: TALK };

/** What a machine's program says first, which begins no run on a pi that stalls. */
const FIRST = "No builder answers.";

/** Put `said` in the session's inbox as a writer does, named for `ms`. */
function lay(root: string, said: object, ms = Date.now()): void {
	const inbox = inboxOf(root, ADDRESS);
	mkdirSync(inbox, { recursive: true });
	writeFileSync(join(inbox, `${ms}-0a0b0c0d.json`), JSON.stringify(said));
}

/** The steers waiting in the session's inbox, as their files say them. */
function waiting(root: string): { name: string; said: unknown }[] {
	const inbox = inboxOf(root, ADDRESS);
	return readdirSync(inbox)
		.filter((name) => name.endsWith(".json"))
		.sort()
		.map((name) => ({
			name,
			said: JSON.parse(readFileSync(join(inbox, name), "utf8")),
		}));
}

/**
 * Have `seat` hold whatever it is handed next: earlier words are with
 * a pi that begins no run with them, so what follows waits here.
 */
async function holding(seat: ReturnType<typeof steeredPi>): Promise<void> {
	seat.stall();
	giveSteer(seat.root, ADDRESS, {
		text: FIRST,
		from: "machine",
		by: "nix-offload",
	});
	await seat.look();
}

/** Each time `seat` said the person talked, which lifts a pause of theirs. */
function liftings(seat: ReturnType<typeof steeredPi>): unknown[][] {
	return seat.talked.filter(([, from]) => from === "joel");
}

/** What `seat`'s log was given under `type`. */
function logged(seat: ReturnType<typeof steeredPi>, type: string): unknown[] {
	return seat.logged.filter(([said]) => said === type).map(([, data]) => data);
}

/** A folder of this case's own for a session's looks. */
function looksFolder(): string {
	const made = join(
		tmpdir(),
		`answer-given-back-${process.pid}-${folders.length}`,
	);
	rmSync(made, { recursive: true, force: true });
	mkdirSync(made, { recursive: true });
	folders.push(made);
	return made;
}

const asking: Pointing = {
	kind: "page",
	target: "https://example.test/tie",
	title: "The tie",
	why: "The list is live.",
	ask: "Keep it?",
	choices: ["Keep It", "Roll It Back"],
};

/** His pick on `look`, as its file says it. */
const pickOn = (look: Look) => ({
	act: "answer",
	look: look.id,
	value: "Keep It",
	...(look.raised === undefined ? {} : { raised: look.raised }),
	...HIS,
});

describe("the person's words to an ask of no choices, held as a run begins", () => {
	/** A seat that asked, holds his answer and ends; what its wants said since. */
	async function endedHolding(over: object = {}) {
		const seat = seatOf();
		const heard = hearing(seat);
		const want = closingAsk();
		await holding(seat);
		const asked = heard.length;
		lay(seat.root, { act: "answer", want, other: WORDS, ...HIS, ...over });
		await seat.look();
		return { seat, heard, asked };
	}

	it("are in its inbox again once the seat ends, as a talk of theirs written to that ask, and the ask is not raised again", async () => {
		const { seat, heard, asked } = await endedHolding();
		const since = heard.length;

		seat.end();

		const back = waiting(seat.root);
		expect(back.map((one) => one.said)).toEqual([
			{ text: expect.stringMatching(/\n\nYes, go with your choice/), ...HIS },
		]);
		const { text } = back[0]?.said as { text: string };
		expect(text.endsWith(`\n\n${WORDS}`), "their words whole").toBe(true);
		expect(text, "names the ask they were shown").toContain(
			`in a line written to an earlier ask of yours: "${ASK}"`,
		);
		expect(logged(seat, GIVEN_BACK_ENTRY)).toEqual([
			{
				file: expect.stringMatching(/\.json$/),
				address: ADDRESS,
				talk: TALK,
				why: SEAT_ENDED,
				back: back[0]?.name,
				answer: "ask",
			},
		]);
		expect(logged(seat, UNHANDED_ENTRY), "kept in no log alone").toEqual([]);
		expect(heard.slice(since), "nothing raised by the giving back").toEqual([]);
		expect(heard.length, "nor by the answer").toBe(asked);
		expect(liftings(seat), "their pause lifted once").toEqual([
			[ANSWERED, "joel"],
		]);
	});

	it("are taken once by the seat that follows, as a line of theirs", async () => {
		const { seat } = await endedHolding();
		seat.end();
		const next = seatAfter(seat);
		const heard = hearing(next);

		await next.look();
		await next.look();

		expect(next.read, "read once").toHaveLength(1);
		const text = next.read[0] ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), text).toBe(true);
		expect(isOthersSteerText(text), "read as the person's own").toBe(false);
		expect(text, "written to the ask they were shown").toContain(`"${ASK}"`);
		const talk = next.emitted.filter(([name]) => name === PERSON_TALKED);
		expect(talk, "their talk, said once").toHaveLength(1);
		expect(talkedAt(talk[0]?.[1])?.toISOString(), "when they answered").toBe(
			ANSWERED,
		);
		expect(waiting(next.root), "left in no inbox").toEqual([]);
		expect(heard, "no ask raised by it").toEqual([]);
		expect(logged(next, EARLIER_ENTRY), "counted no second time").toEqual([]);
		// Known and kept: a talk's road says their pause lifted again, at
		// the time the first seat said it.
		expect(liftings(next)).toEqual([[ANSWERED, "joel"]]);
	});

	it("are given back the same way where pi takes no more", async () => {
		const seat = seatOf();
		hearing(seat);
		const want = closingAsk();
		seat.giveUp();
		lay(seat.root, { act: "answer", want, other: WORDS, ...HIS });

		await seat.look();

		expect(waiting(seat.root).map((one) => one.said)).toEqual([
			{ text: expect.stringContaining(`"${ASK}"`), ...HIS },
		]);
		expect(logged(seat, GIVEN_BACK_ENTRY)).toEqual([
			expect.objectContaining({ why: PI_GONE, answer: "ask" }),
		]);
	});

	// Known and kept until a session gives a steer back through its
	// node: the file given back bears no mark of the node's, so a node
	// that knows the word vouches for none of it.
	it("reach the seat that follows whole, as a writer's nobody vouches for, where its node says it laid no such file", async () => {
		const { seat } = await endedHolding();
		seat.end();
		const [back] = waiting(seat.root);
		const next = seatAfter(seat, { node: { kind: "nothing" } });

		await next.look();

		expect(next.read, "read once").toHaveLength(1);
		const text = next.read[0] ?? "";
		expect(text.endsWith(`\n\n${WORDS}`), text).toBe(true);
		expect(isOthersSteerText(text), "under the harness's header").toBe(true);
		expect(next.emitted.filter(([name]) => name === PERSON_TALKED)).toEqual([]);
		// What a count of answers given back and taken unvouched joins on.
		expect(logged(next, STEER_UNVOUCHED)).toEqual([
			expect.objectContaining({ name: back?.name, read: "unvouched" }),
		]);
	});

	it("are still a page's to the seat that follows, where a page said them", async () => {
		const { seat } = await endedHolding({ asked: { surface: "page" } });
		seat.end();
		const next = seatAfter(seat);

		await next.look();

		expect(isPageLine(next.read[0] ?? ""), next.read[0]).toBe(true);
	});

	it("are kept in the log, said the person's, where the disk refuses the file", async () => {
		const { seat } = await endedHolding();
		const inbox = inboxOf(seat.root, ADDRESS);
		rmSync(inbox, { recursive: true, force: true });
		writeFileSync(inbox, "no folder");

		seat.end();

		expect(logged(seat, GIVEN_BACK_ENTRY)).toEqual([]);
		expect(logged(seat, UNHANDED_ENTRY)).toEqual([
			{
				text: expect.stringMatching(/\n\nYes, go with your choice/),
				why: SEAT_ENDED,
				whose: "person",
			},
		]);
	});
});

describe("the person's answer to a look, held as a run begins", () => {
	/** A seat whose look he answered, holding the answer as it ends. */
	async function endedHolding() {
		const looks = looksFolder();
		const look = pointAt(looks, asking, { session: SESSION });
		const seat = seatOf({ looks });
		await holding(seat);
		lay(seat.root, pickOn(look));
		await seat.look();
		seat.end();
		return { seat, looks };
	}

	it("is in its inbox again once the seat ends, as a talk of what they picked, and the look stays answered", async () => {
		const { seat, looks } = await endedHolding();

		const back = waiting(seat.root);
		expect(back.map((one) => one.said)).toEqual([
			{ text: expect.stringContaining("They picked: Keep It."), ...HIS },
		]);
		expect(logged(seat, GIVEN_BACK_ENTRY)).toEqual([
			{
				file: expect.stringMatching(/\.json$/),
				address: ADDRESS,
				talk: TALK,
				why: SEAT_ENDED,
				back: back[0]?.name,
				answer: "look",
			},
		]);
		expect(logged(seat, UNHANDED_ENTRY), "kept in no log alone").toEqual([]);
		expect(looksIn(looks).map((held) => [held.state, held.how])).toEqual([
			["resolved", "answered: Keep It"],
		]);
	});

	it("is taken once by the seat that follows, as a line of theirs, and the look is as it was", async () => {
		const { seat, looks } = await endedHolding();
		const next = seatAfter(seat, { looks });

		await next.look();
		await next.look();

		expect(next.read, "read once").toHaveLength(1);
		const text = next.read[0] ?? "";
		expect(text, "what they picked").toContain("They picked: Keep It.");
		expect(text, "and of which look").toContain(`"${asking.title}"`);
		expect(isOthersSteerText(text), "read as the person's own").toBe(false);
		expect(waiting(next.root), "left in no inbox").toEqual([]);
		expect(looksIn(looks).map((held) => [held.state, held.how])).toEqual([
			["resolved", "answered: Keep It"],
		]);
	});
});

describe("a talk a page said, held as a run begins", () => {
	it("is still a page's to the seat that follows", async () => {
		const seat = seatOf();
		await holding(seat);
		lay(seat.root, { text: WORDS, ...HIS, asked: { surface: "page" } });
		await seat.look();
		seat.end();
		const next = seatAfter(seat);

		await next.look();

		expect(next.read, "read once").toHaveLength(1);
		expect(isPageLine(next.read[0] ?? ""), next.read[0]).toBe(true);
	});
});
