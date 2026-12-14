/**
 * An answer from away that names an approval a session said: the
 * person's Withdraw on another machine. The session whose own log
 * says it posted that approval asks, on pi's bus, for it to be taken
 * back, however long ago it was and whatever its presence still
 * lists; an answer that names none its log holds, one taken back
 * already, or one nothing on the bus hears does nothing and says so
 * on their list.
 */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { MeshState } from "../../../extensions/mesh-workflow/peer/mesh.ts";
import { createSteerer } from "../../../extensions/mesh-workflow/peer/steerer.ts";
import type { GivenAnswer } from "../../../lib/internal/session/wants.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { talkFile } from "../../../lib/mesh/talk.ts";

const ADDRESS = "A1B2C3";
const SESSION = "s-approved";
const AT = "2026-12-14T06:00:00.000Z";
const TALK = "said-1-ab";
const ASKED = "session:approval-withdraw:v1";
const GONE =
	"this session holds no approval said then that still stands, so nothing was taken back";
const UNHEARD =
	"this session's review tools aren't there to take an approval back, so it stands";

let roots: string[] = [];
afterEach(() => {
	for (const root of roots) rmSync(root, { recursive: true, force: true });
	roots = [];
});

/** A folder of this case's own, gone when it ends. */
function folder(): string {
	const made = mkdtempSync(join(tmpdir(), "approval-answered-"));
	roots.push(made);
	return made;
}

/** An approval as its session said it at {@link AT}, `over` its fields. */
const approved = (over: object = {}) => ({
	at: AT,
	ref: "world#3101",
	what: "Approved Harbour/world#3101",
	approval: {
		change: "https://github.com/Harbour/world/pull/3101",
		review: "77",
		...over,
	},
});

/** The log's entry of an approval its session posted. */
const posted = (landing: object) => ({
	type: "custom",
	customType: "review-approved",
	data: landing,
});

/** The log's entry of a try at taking the approval of {@link AT} back. */
const tried = (how: string) => ({
	type: "custom",
	customType: "review-withdrawn",
	data: { approval: AT, at: "2026-12-14T07:00:00.000Z", how },
});

/**
 * A session whose log holds `log` and whose presence keeps `presence`,
 * and what it said on the bus, where the review tools hear it or not.
 */
function sessionThatSaid(
	log: readonly object[],
	{ presence = [] as readonly object[], hears = true } = {},
) {
	const asked: { event: string; data: unknown }[] = [];
	const told: string[] = [];
	const state = {
		peer: { addresses: [ADDRESS], session: SESSION, landings: presence },
		paths: {},
		ctx: {
			isIdle: () => true,
			hasUI: true,
			ui: { notify: (text: string) => told.push(text) },
			sessionManager: { getSessionId: () => SESSION, getEntries: () => log },
		},
		pi: {
			on: () => undefined,
			events: {
				emit: (event: string, data: unknown) => {
					asked.push({ event, data: { ...(data as object) } });
					if (hears && event === ASKED) {
						(data as { heard: boolean }).heard = true;
					}
				},
				on: () => () => undefined,
			},
		},
	};
	// The steerer is wired against the whole peer state; these are the
	// parts an answer to an approval reaches.
	const m = state as unknown as MeshState;
	return {
		m,
		told,
		asked: () => asked.filter((one) => one.event === ASKED),
		others: () => asked.filter((one) => one.event !== ASKED),
	};
}

/**
 * Hand the session an answer to an approval from away, as its inbox
 * does, and answer what the answer's talk then says of it for their
 * list.
 */
function answered(
	one: ReturnType<typeof sessionThatSaid>,
	given: GivenAnswer,
	want = `approval:${AT}`,
): { stage: string; why?: string }[] {
	const inbox = inboxOf(folder(), ADDRESS);
	createSteerer(one.m).answerFromAway(
		{ text: "", act: "answer", from: "joel", want, given, file: "f", id: TALK },
		inbox,
	);
	return readFileSync(talkFile(inbox, TALK), "utf8")
		.trim()
		.split("\n")
		.map((line) => {
			const { stage, why } = JSON.parse(line);
			return why === undefined ? { stage } : { stage, why };
		});
}

describe("an answer from away that names an approval", () => {
	it("asks once for the approval its log says it posted then, whatever its presence lists", () => {
		const said = approved();
		const one = sessionThatSaid([
			{ type: "message", message: { role: "user", content: "approve it" } },
			posted(said),
		]);

		const marks = answered(one, { value: "withdraw" });

		expect(one.asked()).toEqual([
			{ event: ASKED, data: { approved: said, heard: false } },
		]);
		// An approval taken back starts no turn, so it answers no question
		// the session's last reply asked: nothing else is said on its bus.
		expect(one.others(), "the ask is all its bus hears").toEqual([]);
		expect(one.told, "nothing is said in its window").toEqual([]);
		expect(marks).toEqual([{ stage: "delivered" }, { stage: "replied" }]);
	});

	it("asks again for one its host refused to take back", () => {
		const one = sessionThatSaid([
			posted(approved()),
			tried("HTTP 403: Forbidden"),
		]);

		const marks = answered(one, { value: "withdraw" });

		expect(one.asked()).toHaveLength(1);
		expect(marks).toEqual([{ stage: "delivered" }, { stage: "replied" }]);
	});

	it("says the approval stands where nothing on the bus hears the ask", () => {
		const one = sessionThatSaid([posted(approved())], { hears: false });

		const marks = answered(one, { value: "withdraw" });

		expect(one.asked()).toHaveLength(1);
		expect(one.told).toEqual([
			`An answer from outside this window came to take back an approval: ${UNHEARD}.`,
		]);
		expect(marks).toEqual([{ stage: "failed", why: UNHEARD }]);
	});

	const merged = { at: AT, ref: "world#3101", what: "merged" };

	it.each([
		[
			"an approval said at another time",
			[posted(approved())],
			"approval:2026-12-14T06:00:00.001Z",
			{ value: "withdraw" },
		],
		[
			"one taken back already",
			[posted(approved()), tried("HTTP 502"), tried("dismissed")],
			`approval:${AT}`,
			{ value: "withdraw" },
		],
		[
			"a landing its log keeps as no approval",
			[posted(merged)],
			`approval:${AT}`,
			{ value: "withdraw" },
		],
		["no time", [posted(approved())], "approval:", { value: "withdraw" }],
		[
			"a value that takes nothing back",
			[posted(approved())],
			`approval:${AT}`,
			{ value: "keep" },
		],
		["words", [posted(approved())], `approval:${AT}`, { other: "withdraw" }],
	] as const)(
		"does nothing for an answer that names %s",
		(_, held, want, given) => {
			const one = sessionThatSaid(held);

			const marks = answered(one, given, want);

			expect(one.asked(), "nothing is asked to be taken back").toEqual([]);
			expect(one.told, "and its window says why").toEqual([
				`An answer from outside this window came to take back an approval: ${GONE}.`,
			]);
			expect(marks).toEqual([{ stage: "failed", why: GONE }]);
		},
	);

	it("does nothing for an approval only its presence lists", () => {
		const one = sessionThatSaid([], { presence: [approved()] });

		const marks = answered(one, { value: "withdraw" });

		expect(one.asked(), "nothing is asked to be taken back").toEqual([]);
		expect(marks).toEqual([{ stage: "failed", why: GONE }]);
	});
});
