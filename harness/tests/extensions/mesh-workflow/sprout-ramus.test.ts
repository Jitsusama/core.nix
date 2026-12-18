/**
 * mesh_sprout given a title: a piece of the session's hypha starts as
 * a lane extending a ramus under it, in the one call, and no road
 * fails.
 *
 * The person, 18 December 2026: a piece with a purpose of its own gets
 * a ramus under the one it serves, on every machine. From a cloud
 * machine such a piece was sprouted naming no hypha and made a hypha
 * of its own at the top of the tree, dozens in a night. Where the
 * ramus can't be given to the lane's machine the piece still starts,
 * as it did before, and the ramus germinated for it is taken back.
 */

import { describe, expect, it } from "vitest";
import { sproutFrom } from "../../../extensions/mesh-workflow/tools/sprout.ts";
import type { RamusRoad } from "../../../extensions/mesh-workflow/tools/sprout-ramus.ts";
import type {
	Ramus,
	TakenBack,
} from "../../../lib/internal/quest/sessions/ramus-ask.ts";
import type { Ran, RunProgram } from "../../../lib/mesh/sprout.ts";
import { AT_ITS_NODE, inTurn, SPROUTED, said, seat } from "./support/sprout.ts";

const RAMUS = "QEST-20261218-R4MU5A";
const LEAD = "QEST-20261217-L34D0A";

/** A ramus germinated for the call under the session's hypha. */
const MADE: Ramus = { ramus: RAMUS, under: LEAD, made: true };

/** A worker's start that began. */
const BEGAN: Ran = { code: 0, stdout: SPROUTED, stderr: "" };

/** A node's refusal, as `mycelium sprout -o json` prints it. */
const refusing = (why: string): Ran => ({
	code: 0,
	stdout: `${JSON.stringify({ Err: why })}\n`,
	stderr: "",
});

const CANT_GIVE = `skiff can't give tern hypha ${RAMUS} to write, so nothing was started: a sprout that names no hypha starts a session that makes a hypha of its own`;

/** A road that answers `came` for a ramus and keeps what it was asked. */
function road(came: Ramus, back: TakenBack = { back: true }) {
	const wanted: { title: string; note: string }[] = [];
	const taken: { ramus: string; why: string }[] = [];
	const ramus: RamusRoad = {
		wanted: async (title, note) => {
			wanted.push({ title, note });
			return came;
		},
		back: async (id, why) => {
			taken.push({ ramus: id, why });
			return back;
		},
	};
	return { ramus, wanted, taken };
}

/** What a call says beside its words and its title. */
type Beside = Omit<Parameters<typeof sproutFrom>[0], "words" | "title">;

/**
 * Sprout the tea service with the title "Brew the tea" from a worker's
 * seat on the `via` road, or on none, mycelium answering each of
 * `rans` in turn. Asked what a sprout takes, it prints the word that
 * asks a hypha be given only where it `gives`.
 */
async function brewed(
	rans: readonly Ran[],
	via: ReturnType<typeof road> | undefined,
	beside: Beside = {},
	gives = true,
) {
	const { run, args } = inTurn(rans);
	const taking: RunProgram = async (program, asked, options) =>
		asked.includes("--help")
			? {
					code: 0,
					stdout: `      --quest <ID>\n${gives ? "      --give\n" : ""}`,
					stderr: "",
				}
			: run(program, asked, options);
	const answer = await sproutFrom(
		{ words: "brew the tea", title: "Brew the tea", kind: "find", ...beside },
		"/work",
		"42P0R4",
		taking,
		undefined,
		{
			...seat(),
			name: (again = "") =>
				again === "" ? "sprout-17-4bca" : "sprout-18-0c11",
			mints: () => "QEST-20261218-M1NT3D",
			...(via ? { ramus: via.ramus } : {}),
		},
	);
	return { answer, args, text: said(answer) };
}

/** The words of a run of mycelium that name a hypha or an id for one. */
const hyphae = (args: readonly string[] | undefined): string[] =>
	(args ?? []).filter((arg) => arg.startsWith("--quest") || arg === "--give");

describe("mesh_sprout given a title, from a session on a cloud machine", () => {
	it("germinates the ramus first, its note the words, and names it to the sprout with the ask that it be given", async () => {
		const via = road(MADE);

		const { args, text } = await brewed([BEGAN], via);

		expect(via.wanted).toEqual([
			{ title: "Brew the tea", note: "brew the tea" },
		]);
		expect(hyphae(args[0])).toEqual([`--quest=${RAMUS}`, "--give"]);
		expect(args, "asked once").toHaveLength(1);
		expect(text).toContain(
			`Its session extends ramus R4MU5A (${RAMUS}), germinated under L34D0A for this piece with the words as its note, and makes no hypha; this session stays on L34D0A.`,
		);
		expect(via.taken, "a ramus a lane began for stands").toEqual([]);
	});

	it("says the address its cell will stand as is the ramus's tag, and names no id minted for a hypha", async () => {
		const { args, text } = await brewed([BEGAN], road(MADE));

		expect(text).toContain(
			"Its address will be R4MU5A once its session extends the ramus, as its first words tell it to; where that is refused it says so to this session and does nothing more.",
		);
		expect(text).not.toContain("M1NT3D");
		expect(args[0]?.join(" ")).not.toContain("M1NT3D");
	});

	it("says a ramus that stood already was named and none germinated", async () => {
		const { text } = await brewed(
			[BEGAN],
			road({ ramus: RAMUS, under: LEAD, made: false }),
		);

		expect(text).toContain(
			`Its session extends ramus R4MU5A (${RAMUS}), which stood under L34D0A with this title already, so none was germinated, and makes no hypha; this session stays on L34D0A.`,
		);
	});

	it.each([
		["the ramus can't be given to the lane's machine", refusing(CANT_GIVE)],
		[
			"its node is from before a sprout asked a gift",
			refusing(
				"the node here is older than --give, so nothing was started: `mycelium sprout -- WORDS`, with no --quest and no --give, starts a lane that makes a hypha of its own",
			),
		],
		[
			"the socket asked gives none",
			refusing(
				"skiff gives no hypha on a sprout at its own socket, so nothing was started: ask again without `give`, and its session is told the hypha all the same",
			),
		],
		[
			"this machine's mycelium is from before the word",
			{
				code: 64,
				stdout: "",
				stderr: "mycelium: unexpected argument '--give' found\n",
			},
		],
	])(
		"starts the piece as a cell of its own where %s, takes the ramus back and says so and why",
		async (_why, refusal) => {
			const via = road(MADE);

			const { args, text, answer } = await brewed([refusal, BEGAN], via);

			expect(hyphae(args[0]), "asked first naming the ramus").toEqual([
				`--quest=${RAMUS}`,
				"--give",
			]);
			expect(
				hyphae(args[1]),
				"then naming no hypha, as before a title",
			).toEqual(["--quest-as=QEST-20261218-M1NT3D"]);
			expect(
				[args[0], args[1]].map((asked) =>
					asked?.find((arg) => arg.startsWith("--once")),
				),
				"under a name of its own",
			).toEqual(["--once=sprout-17-4bca", "--once=sprout-18-0c11"]);
			expect(text).toMatch(/^Asked on skiff, held there as 221afaaf:/u);
			expect(text).toContain(
				`The piece was asked first as a lane extending ramus R4MU5A (${RAMUS}), and nothing began of it. So it was asked again naming no hypha and became a cell of its own, which makes a hypha of its own and extends no ramus. Ramus R4MU5A, germinated for it, was taken back. The first ask was answered: "`,
			);
			expect(via.taken).toEqual([
				{
					ramus: RAMUS,
					why: "mesh_sprout germinated it for a piece no lane began for, which started as a cell of its own",
				},
			]);
			expect(answer.details).toMatchObject({ sprouted: { machine: "skiff" } });
		},
	);

	it("quotes the node's own words of why last and in marks, since they may be another machine's", async () => {
		const { text } = await brewed([refusing(CANT_GIVE), BEGAN], road(MADE));

		const quoted = `The first ask was answered: "${CANT_GIVE}"`;
		expect(text.slice(-quoted.length), "it ends on the quote").toBe(quoted);
	});

	it("asks the piece again under a name of its own where the call brought an earlier answer's", async () => {
		const { args } = await brewed([refusing(CANT_GIVE), BEGAN], road(MADE), {
			name: "sprout-9-aaaa",
		});

		expect(
			[args[0], args[1]].map((asked) =>
				asked?.find((arg) => arg.startsWith("--once")),
			),
		).toEqual(["--once=sprout-9-aaaa", "--once=sprout-18-0c11"]);
	});

	it("names no ramus to an ask again under the name a piece went by as a cell of its own, whatever title it brings", async () => {
		const unanswered = { code: null, stdout: "", stderr: "", timedOut: true };
		const first = await brewed([refusing(CANT_GIVE), unanswered], road(MADE));
		expect(first.text).toContain('and name: "sprout-18-0c11"');
		const via = road(MADE);

		const { args, text } = await brewed([BEGAN], via, {
			name: "sprout-18-0c11",
		});

		expect(via.wanted, "no ramus is asked for").toEqual([]);
		expect(args, "asked once").toHaveLength(1);
		expect(args[0]).toContain("--once=sprout-18-0c11");
		expect(args[0]).not.toContain(`--quest=${RAMUS}`);
		const why =
			"The title was left out of this ask: under this name the piece was asked before as a cell of its own, and an ask again under it joins that start.";
		expect(text.slice(-why.length), "it ends on why").toBe(why);
	});

	it("starts the piece no other way where a session extends the ramus already, and says who", async () => {
		const via = road({ ramus: RAMUS, under: LEAD, made: false });

		const { args, text } = await brewed(
			[
				refusing(
					`skiff starts no second session on hypha ${RAMUS}, which 7EAP0T extends, so nothing was started: a sprout that names no hypha starts a session that makes a hypha of its own`,
				),
				BEGAN,
			],
			via,
		);

		expect(args, "asked once").toHaveLength(1);
		expect(via.taken).toEqual([]);
		const extended = `Ramus R4MU5A (${RAMUS}) of this title stands under L34D0A and 7EAP0T extends it, so the piece is in work already and was started no other way. Send 7EAP0T what is new with mesh_send, or give another title for another piece.`;
		expect(text.slice(-extended.length), "it ends on who").toBe(extended);
	});

	it("germinates no ramus where this machine's mycelium prints no word for giving one, and starts the piece as a cell of its own", async () => {
		const via = road(MADE);

		const { args, text } = await brewed([BEGAN], via, {}, false);

		expect(via.wanted, "no ramus is asked for").toEqual([]);
		expect(hyphae(args[0])).toEqual(["--quest-as=QEST-20261218-M1NT3D"]);
		const why =
			"This machine's mycelium is from before a sprout could ask that a hypha be given to the machine its session lands on, so the title named no ramus and the piece was asked as a cell of its own, which makes a hypha of its own.";
		expect(text.slice(-why.length), "it ends on why").toBe(why);
	});

	it("starts the piece as a cell of its own where the session has no road to the hypha workflow, and says so", async () => {
		const { args, text } = await brewed([BEGAN], undefined);

		expect(hyphae(args[0])).toEqual(["--quest-as=QEST-20261218-M1NT3D"]);
		const why =
			"This session has no road to the hypha workflow, so the title named no ramus and the piece was asked as a cell of its own, which makes a hypha of its own.";
		expect(text.slice(-why.length), "it ends on why").toBe(why);
	});

	it("says a ramus that could not be taken back stands, and how to regress it", async () => {
		const { text } = await brewed(
			[refusing(CANT_GIVE), BEGAN],
			road(MADE, { stands: "a session is recorded on R4MU5A" }),
		);

		expect(text).toContain(
			"Ramus R4MU5A, germinated for it, could not be taken back (a session is recorded on R4MU5A): regress it with hypha regress, id R4MU5A and a reason.",
		);
	});

	it("takes back no ramus that stood before the call", async () => {
		const via = road({ ramus: RAMUS, under: LEAD, made: false });

		const { text } = await brewed([refusing(CANT_GIVE), BEGAN], via);

		expect(via.taken).toEqual([]);
		expect(text).toContain(
			"Ramus R4MU5A stood before this call and stands still: where no session comes to extend it, regress it with hypha regress, id R4MU5A and a reason.",
		);
	});

	it("says what the second ask came to where it began nothing either, the ramus taken back all the same", async () => {
		const via = road(MADE);

		const { text } = await brewed(
			[
				refusing(CANT_GIVE),
				refusing("skiff has no seat free for another lane"),
			],
			via,
		);

		expect(text).toMatch(
			/^⊘ Nothing was sprouted: skiff has no seat free for another lane/u,
		);
		expect(text).toContain(
			"So it was asked again naming no hypha, as a cell of its own, which this answer opens with; an ask again under the name it gives is asked so too, whatever title it brings. Ramus R4MU5A, germinated for it, was taken back.",
		);
		expect(via.taken).toHaveLength(1);
	});

	it.each([
		[
			"a refusal that doesn't say nothing began",
			refusing("tern has no seat free for another lane"),
		],
		[
			"an ask nothing answered in time",
			{ code: null, stdout: "", stderr: "", timedOut: true },
		],
	])(
		"keeps the ramus and asks nothing more after %s, since a lane may have begun for it",
		async (_what, came) => {
			const via = road(MADE);

			const { args, text } = await brewed([came, BEGAN], via);

			expect(args, "asked once").toHaveLength(1);
			expect(via.taken).toEqual([]);
			expect(text).toContain(
				`Ramus R4MU5A (${RAMUS}), germinated for this piece, stands under L34D0A: nothing says whether a lane began for it, so it was not taken back and the piece was asked no other way. If you ask again, give this title too, so this ramus is named and none is germinated beside it. Where no session comes to extend it, regress it with hypha regress, id R4MU5A and a reason.`,
			);
		},
	);

	it.each([
		[
			"the session extends no hypha",
			{ none: true } as const,
			"This session extends no hypha, so the title named no ramus and the piece was asked as a cell of its own, which makes a hypha of its own.",
		],
		[
			"none was germinated",
			{ refused: "the hypha folders didn't answer a read in time" } as const,
			"No ramus was germinated (the hypha folders didn't answer a read in time), so the title named no ramus and the piece was asked as a cell of its own, which makes a hypha of its own.",
		],
		[
			"nothing answered the ask for one",
			{ unanswered: true } as const,
			"Nothing answered this session's ask for a ramus in time, so the title named no ramus and the piece was asked as a cell of its own, which makes a hypha of its own.",
		],
	])(
		"starts the piece as a cell of its own where %s, and says why",
		async (_why, came, why) => {
			const { args, text } = await brewed([BEGAN], road(came));

			expect(hyphae(args[0])).toEqual(["--quest-as=QEST-20261218-M1NT3D"]);
			expect(text).toMatch(/^Asked on skiff, held there as 221afaaf:/u);
			expect(text.slice(-why.length), "it ends on why").toBe(why);
		},
	);

	it("asks for no ramus where the call gives no title, and goes as before", async () => {
		const via = road(MADE);
		const { run, args } = inTurn([BEGAN]);

		await sproutFrom(
			{ words: "brew the tea", kind: "find" },
			"/work",
			"42P0R4",
			run,
			undefined,
			{ ...seat(), ramus: via.ramus },
		);

		expect(via.wanted).toEqual([]);
		expect(hyphae(args[0])).toEqual([]);
	});
});

describe("mesh_sprout given a title, from a session that asks its node's own socket", () => {
	it("starts nothing and germinates none, and says the calls that make the ramus there", async () => {
		const via = road(MADE);
		const { run, args } = inTurn([BEGAN]);

		const answer = await sproutFrom(
			{ words: "brew the tea", title: "Brew the tea", kind: "find" },
			"/work",
			"42P0R4",
			run,
			undefined,
			{ ...AT_ITS_NODE, ramus: via.ramus },
		);

		expect(said(answer)).toBe(
			"⊘ Nothing was sprouted: this session asks its machine's own node, which gives no hypha to the machine a sprout lands on, so a title starts no ramus from here and nothing was asked. Germinate the ramus with hypha germinate (kind ramus, leading this hypha, this title, a note saying what done is) and start its session with hypha inoculate, which shares the ramus with the machine it names; or call mesh_sprout again with title left out, for a cell that makes a hypha of its own.",
		);
		expect(args).toEqual([]);
		expect(via.wanted).toEqual([]);
	});
});
