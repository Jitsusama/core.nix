/**
 * An act held for the person's word stays theirs to answer while its
 * session is parked, and their answer wakes the session to do it.
 *
 * A parked session's process is gone, so the row that holds its act
 * is lowered as it parks, and the person's daemon lets an ask go as
 * soon as a presence is heard without it: such a park took the row
 * off their list with no key of theirs, where Joel had said "we can't
 * have things waiting on me that i can't interact with". So the
 * session names the row on the bus as it parks, before it lowers it,
 * for its presence to name through the park; the start their pick
 * wakes raises it as the row it was and says none rests; and an
 * answer that reaches the session before that start has the row
 * raised for it, where one that reaches it as it parks does not.
 */

import { describe, expect, it } from "vitest";
import {
	HELD_ASKS,
	HELD_ASKS_DUE,
	type HeldAsk,
} from "../../../../lib/internal/session/held-asks.ts";
import { PARK_UNDONE, PARKING } from "../../../../lib/internal/session/park.ts";
import { answerWant, wantId } from "../../../../lib/internal/session/wants.ts";
import { session } from "../../support/asked-review.ts";
import {
	aHomeEachCase,
	processEnds,
	rowsHeard,
} from "../../support/held-rows.ts";
import { HEADLESS } from "../../support/review-extension.ts";

aHomeEachCase("held-rows-park-");

const ID = HEADLESS.sessionManager.getSessionId();

/** A row as the person's launcher hears it while it stands. */
type Row = ReturnType<ReturnType<typeof rowsHeard>["row"]>;

/**
 * A session over morgan's changes, with no window, `started` or only
 * loaded: the rows it raises, and each saying of the asks it holds
 * and says no more, with the row that stood as it was said.
 */
const over = async (pulls: number[], started = true) => {
	const made = session(pulls);
	const { row } = rowsHeard();
	const said: { held: readonly HeldAsk[]; stood: Row }[] = [];
	made.stub.pi.events.on(HELD_ASKS, (data: unknown) => {
		const { session: whose, held } = data as {
			session: string;
			held: readonly HeldAsk[];
		};
		if (whose === ID) said.push({ held, stood: row() });
	});
	const start = async () => {
		await made.stub.lifecycle.get("session_start")?.(
			{ type: "session_start", reason: "startup" },
			HEADLESS,
		);
	};
	if (started) await start();
	const offer = (pull: number, action: string) =>
		made.call("review_offer", pull, { action }, HEADLESS);
	const emit = (name: string) =>
		made.stub.pi.events.emit(name, { session: ID, addresses: [] });
	return { ...made, offer, row, said, emit, start };
};

/** How a reader of presences knows the row `stood` says. */
const nameOf = (stood: Row) => ({
	want: wantId("approval", stood?.since ?? ""),
	raised: stood?.ask?.raised,
});

describe("an act held for the person's word, as its session parks", () => {
	it("is named on the bus while its row still stands, and only then lowered", async () => {
		const { offer, row, said, emit } = await over([71]);
		await offer(71, "close");
		const was = row();

		emit(PARKING);

		expect(said.at(-1)?.held).toEqual([nameOf(was)]);
		expect(said.at(-1)?.stood, "it was lowered before it was named").toEqual(
			was,
		);
		expect(row(), "a parked session's row stood on").toBeUndefined();
	});

	it("is left as it stands by a park of another session, its taking back and an answer to it", async () => {
		const { offer, row, said, stub } = await over([72]);
		await offer(72, "close");
		const was = row();
		const before = said.length;

		for (const name of [PARKING, PARK_UNDONE, HELD_ASKS_DUE]) {
			stub.pi.events.emit(name, { session: "another", addresses: [] });
		}

		expect(row()).toEqual(was);
		expect(said).toHaveLength(before);
	});

	it("rests on, named, for an answer that reaches its session between the park's word and its end", async () => {
		const { offer, row, said, emit } = await over([77]);
		await offer(77, "close");
		const was = row();
		emit(PARKING);

		emit(HELD_ASKS_DUE);

		expect(row(), "a session about to go raised it again").toBeUndefined();
		expect(said.at(-1)?.held).toEqual([nameOf(was)]);
	});

	it("stands again as the row it was where the park is taken back, and is named no more", async () => {
		const { offer, row, said, emit } = await over([73]);
		await offer(73, "close");
		const was = row();
		emit(PARKING);

		emit(PARK_UNDONE);

		expect(row(), "its start, its words or its count moved").toEqual(was);
		expect(said.at(-1)?.held).toEqual([]);
		expect(said.at(-1)?.stood, "it was named no more before it stood").toEqual(
			was,
		);
	});

	it("is done on their pick by the session it wakes, which says none rests once the row stands", async () => {
		const first = await over([74]);
		await first.offer(74, "close");
		const was = first.row();
		first.emit(PARKING);
		processEnds();

		const { offer, row, said, stub } = await over([74]);

		expect(row(), "its start, its words or its count moved").toEqual(was);
		expect(said.at(-1)).toEqual({ held: [], stood: was });
		const taken = answerWant(
			nameOf(was).want,
			{ value: was?.ask?.choices[0]?.value ?? "" },
			undefined,
			nameOf(was).raised,
		);
		expect(taken, "the pick that woke it was taken by nothing").toBe(true);
		expect(stub.sent.at(-1)).toMatchObject({
			content: expect.stringMatching(/closing Harbour\/world#74.*do it now/su),
		});
		expect(await offer(74, "close")).not.toContain("wrote this change");
	});

	it("is raised for an answer that reaches the session before its start, and told to it", async () => {
		const first = await over([75]);
		await first.offer(75, "close");
		const was = first.row();
		first.emit(PARKING);
		processEnds();
		// Loaded and not yet started: another extension reads the inbox first.
		const { row, said, stub, emit, start, offer } = await over([75], false);
		expect(row(), "a load raised it").toBeUndefined();

		emit(HELD_ASKS_DUE);

		expect(row(), "its start, its words or its count moved").toEqual(was);
		expect(said, "a load that started nothing said what rests").toEqual([]);
		const taken = answerWant(
			nameOf(was).want,
			{ value: was?.ask?.choices[0]?.value ?? "" },
			undefined,
			nameOf(was).raised,
		);
		expect(taken, "the pick that woke it was taken by nothing").toBe(true);
		expect(stub.sent.at(-1)).toMatchObject({
			content: expect.stringMatching(/closing Harbour\/world#75.*do it now/su),
		});
		// The start that follows keeps their yes and raises nothing.
		await start();
		expect(row(), "the start raised it again").toBeUndefined();
		expect(said.at(-1)?.held).toEqual([]);
		expect(await offer(75, "close")).not.toContain("wrote this change");
	});

	it("says none rests as a session with nothing held starts", async () => {
		const { said } = await over([76]);

		expect(said.map((one) => one.held)).toEqual([[]]);
	});
});
