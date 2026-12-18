/**
 * The ramus the mesh asks the hypha workflow for over the bus: made
 * under the hypha the session extends as the tool's own germinate
 * makes one, found where one of its title stands, and taken back where
 * no lane began for it.
 */

import { cpSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { ramusOver } from "../../../../extensions/mesh-workflow/tools/sprout-ramus.ts";
import { answerRamusAsks } from "../../../../extensions/quest-workflow/sessions/ramus-asked.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { twinOf } from "../../../../lib/internal/quest/creation/id.ts";
import { discoverQuests } from "../../../../lib/internal/quest/discovery/discovery.ts";
import {
	askRamus,
	askRamusBack,
} from "../../../../lib/internal/quest/sessions/ramus-ask.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { fakeCtx, journeyOf, succeeded } from "../_helpers.ts";
import { buildState, createQuest, fixture } from "../support/verbs.ts";

/** Why a ramus is taken back, as its record keeps it. */
const WHY = "no lane began for it";

/** How long an ask waits here: a ramus is made in well under this. */
const WAIT_MS = 20_000;

/**
 * A session that extends a hypha titled Lead, with the workflow
 * answering its bus: the bus, the session and what its hypha is.
 */
async function extending() {
	const state = buildState();
	const pi = fakePi();
	const session = fakeCtx(fixture.root, "sess-lead");
	const { id } = await createQuest(state, "Lead");
	succeeded(await handle(state, pi, session, { action: "load", id }));
	answerRamusAsks(pi, state);
	const held = (hypha: string) =>
		discoverQuests(state.questsRoot).index.quests.get(hypha);
	const front = (hypha: string) => held(hypha)?.doc;
	const dir = (hypha: string) => held(hypha)?.dir ?? "";
	return { state, bus: pi.events, session, lead: id, front, dir };
}

/** Asks for a ramus titled `title` whose note is the tea's brief. */
const wanted = (
	at: Awaited<ReturnType<typeof extending>>,
	title = "Brew the tea",
) =>
	askRamus(
		at.bus,
		{ title, note: "Done once the tea is poured.", session: at.session },
		WAIT_MS,
	);

describe("a ramus asked for over the bus", () => {
	it("is germinated under the hypha the session extends, its title and note as asked, the session staying where it is", async () => {
		const at = await extending();

		const came = await wanted(at);

		if (!("ramus" in came)) throw new Error(JSON.stringify(came));
		expect(came).toEqual({ ramus: came.ramus, under: at.lead, made: true });
		const doc = at.front(came.ramus);
		expect(doc?.frontMatter).toMatchObject({
			kind: "subquest",
			parent: at.lead,
			status: "active",
			sessions: [],
		});
		expect(doc?.title).toBe("Brew the tea");
		expect(doc?.body).toContain("Done once the tea is poured.");
		expect(at.state.questId, "the session stays on its hypha").toBe(at.lead);
	});

	it("names a live ramus of that title that stands under the hypha, and germinates none beside it", async () => {
		const at = await extending();
		const first = await wanted(at);

		const again = await wanted(at, "  Brew   the tea ");

		if (!("ramus" in first)) throw new Error(JSON.stringify(first));
		expect(again).toEqual({ ramus: first.ramus, under: at.lead, made: false });
	});

	it("names a ramus that names the hypha above it by the id it had", async () => {
		const at = await extending();
		const first = await wanted(at);
		if (!("ramus" in first)) throw new Error(JSON.stringify(first));
		const readme = join(at.dir(first.ramus), "README.md");
		const text = readFileSync(readme, "utf8");
		writeFileSync(
			readme,
			text.replace(`parent: ${at.lead}`, `parent: ${twinOf(at.lead)}`),
		);

		const again = await wanted(at);

		expect(again).toEqual({ ramus: first.ramus, under: at.lead, made: false });
	});

	it("names the newest of them by the day each was made, whatever its id opens with", async () => {
		const at = await extending();
		const first = await wanted(at);
		if (!("ramus" in first)) throw new Error(JSON.stringify(first));
		const [oldest, newest] = ["QEST-20200101-AAA111", "HYPH-20991231-BBB222"];
		for (const id of [oldest, newest]) {
			const dir = join(dirname(at.dir(first.ramus)), id);
			cpSync(at.dir(first.ramus), dir, { recursive: true });
			const text = readFileSync(join(dir, "README.md"), "utf8");
			writeFileSync(
				join(dir, "README.md"),
				text.replace(`id: ${first.ramus}`, `id: ${id}`),
			);
		}

		const again = await wanted(at);

		expect(again).toEqual({ ramus: newest, under: at.lead, made: false });
	});

	it("germinates another for another title", async () => {
		const at = await extending();
		const first = await wanted(at);

		const other = await wanted(at, "Warm the pot");

		expect(other).toMatchObject({ made: true });
		expect(other).not.toMatchObject({
			ramus: "ramus" in first ? first.ramus : "",
		});
	});

	it("is reached by the road mesh_sprout asks along, which takes it back too", async () => {
		const at = await extending();
		const road = ramusOver(at.bus, at.session);

		const came = await road?.wanted("Brew the tea", "Done once it is poured.");

		if (!(came && "ramus" in came)) throw new Error(JSON.stringify(came));
		expect(came).toMatchObject({ under: at.lead, made: true });
		expect(await road?.back(came.ramus, WHY)).toEqual({
			back: true,
		});
		expect(at.front(came.ramus)?.frontMatter.status).toBe("retired");
	});

	it("says the session extends no hypha where it extends none", async () => {
		const state = buildState();
		const pi = fakePi();
		answerRamusAsks(pi, state);

		const came = await askRamus(
			pi.events,
			{
				title: "Brew the tea",
				note: "tea",
				session: fakeCtx(fixture.root, "sess-none"),
			},
			WAIT_MS,
		);

		expect(came).toEqual({ none: true });
	});

	it("is unanswered where no workflow hears the bus", async () => {
		const came = await askRamus(
			fakePi().events,
			{
				title: "Brew the tea",
				note: "tea",
				session: fakeCtx(fixture.root, "sess-none"),
			},
			50,
		);

		expect(came).toEqual({ unanswered: true });
	});
});

describe("a ramus taken back over the bus", () => {
	it("is regressed with why, and a second ask for its title germinates anew", async () => {
		const at = await extending();
		const first = await wanted(at);
		if (!("ramus" in first)) throw new Error(JSON.stringify(first));

		const back = await askRamusBack(
			at.bus,
			{ ramus: first.ramus, why: WHY },
			WAIT_MS,
		);

		expect(back).toEqual({ back: true });
		expect(at.front(first.ramus)?.frontMatter.status).toBe("retired");
		expect(journeyOf(at.dir(first.ramus)), "its record says why").toContain(
			WHY,
		);
		const again = await wanted(at);
		expect(again).toMatchObject({ made: true });
		expect(again).not.toMatchObject({ ramus: first.ramus });
	});

	it("stands where a session is recorded on it", async () => {
		const at = await extending();
		const first = await wanted(at);
		if (!("ramus" in first)) throw new Error(JSON.stringify(first));
		// Another session takes the ramus up, as its lane would.
		const lane = buildState();
		succeeded(
			await handle(lane, fakePi(), fakeCtx(fixture.root, "sess-lane"), {
				action: "load",
				id: first.ramus,
			}),
		);

		const back = await askRamusBack(
			at.bus,
			{ ramus: first.ramus, why: WHY },
			WAIT_MS,
		);

		expect(back).toEqual({
			stands: `a session is recorded on ${first.ramus.slice(-6)}`,
		});
		expect(at.front(first.ramus)?.frontMatter.status).toBe("active");
		expect(
			await askRamusBack(at.bus, { ramus: first.ramus, why: WHY }, WAIT_MS),
			"a ramus is asked back once",
		).toEqual({
			stands: `${first.ramus.slice(-6)} was germinated by no ask of this session's`,
		});
	});

	it("stands where the session has since taken up another hypha, which leads no ramus of this one's", async () => {
		const at = await extending();
		const first = await wanted(at);
		if (!("ramus" in first)) throw new Error(JSON.stringify(first));
		const { id: other } = await createQuest(buildState(), "Another");
		succeeded(
			await handle(at.state, fakePi(), at.session, {
				action: "load",
				id: other,
			}),
		);

		const back = await askRamusBack(
			at.bus,
			{ ramus: first.ramus, why: WHY },
			WAIT_MS,
		);

		expect(back).toEqual({
			stands: `${first.ramus.slice(-6)} is no ramus of the hypha this session extends`,
		});
		expect(at.front(first.ramus)?.frontMatter.status).toBe("active");
	});

	it("stands where no ask of this session's germinated it, as a ramus of that title that stood already", async () => {
		const at = await extending();
		const stood = succeeded(
			await handle(at.state, fakePi(), at.session, {
				action: "create",
				kind: "subquest",
				parent: at.lead,
				title: "Brew the tea",
			}),
		).details?.id;
		if (typeof stood !== "string") throw new Error("no ramus was made");
		expect(await wanted(at)).toEqual({
			ramus: stood,
			under: at.lead,
			made: false,
		});

		const back = await askRamusBack(
			at.bus,
			{ ramus: stood, why: WHY },
			WAIT_MS,
		);

		expect(back).toEqual({
			stands: `${stood.slice(-6)} was germinated by no ask of this session's`,
		});
		expect(at.front(stood)?.frontMatter.status).toBe("active");
	});
});

describe("asks for a ramus that cross", () => {
	it("find one ramus where two of one title are asked together, as two calls of one message are", async () => {
		const at = await extending();

		const [first, second] = await Promise.all([wanted(at), wanted(at)]);

		if (!("ramus" in first)) throw new Error(JSON.stringify(first));
		expect(first).toMatchObject({ made: true });
		expect(second).toEqual({ ramus: first.ramus, under: at.lead, made: false });
	});

	it("regress a ramus germinated only after its ask gave up waiting, since the piece started without it", async () => {
		const at = await extending();

		const came = await askRamus(
			at.bus,
			{
				title: "Brew the tea",
				note: "Done once the tea is poured.",
				session: at.session,
			},
			0,
		);

		expect(came).toEqual({ unanswered: true });
		await vi.waitFor(() => {
			const rami = [
				...discoverQuests(at.state.questsRoot).index.quests.values(),
			].filter(({ doc }) => doc.frontMatter.parent === at.lead);
			expect(rami.map(({ doc }) => doc.frontMatter.status)).toEqual([
				"retired",
			]);
		});
	});
});
