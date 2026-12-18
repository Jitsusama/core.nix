/**
 * A conclude counts no box of a plan that is ended and stood in for,
 * and one refused for a plan's boxes names the plan and the first of
 * them.
 *
 * On 18 December a hypha the person asked to close was refused its
 * conclude for "1 item of its plan unchecked". The one item was the
 * box a new plan is written with, in a plan already aborted, and the
 * refusal named neither the plan nor the item: its session could not
 * tell what to do, and went round by ticking the box of a plan nobody
 * was working.
 *
 * So a sporulated plan leaves nothing open on its hypha, and neither
 * does an aborted one once something the hypha delivered is known to
 * have reached the person: the close then says the plan was aborted,
 * why, and what was delivered in its place. With nothing delivered an
 * aborted plan does not make its hypha landed: its boxes hold the
 * conclude, and the session is told so and pointed at regress. And a
 * conclude refused for a plan's boxes says to its session alone which
 * plan it is, the first unchecked item by its number and words, how
 * many more there are, and the ways on. The row that holds a conclude
 * for the person's word says the count, as it did.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { parseDocumentFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { ownChangesBeside } from "../../../../lib/mesh/looks/own-changes.ts";
import { seedQuest } from "../../../core/quest/support/quests.ts";
import { keepStanding } from "../../../support/kept-changes.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { journeyOf, succeeded } from "../_helpers.ts";
import { aRootAndNodeEachCase } from "../support/kestrel-node.ts";
import { theirSession } from "../support/their-session.ts";

const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

/** A file's text. */
const read = (path: string) => readFileSync(path, "utf8");

/** Why a session asks for their word, as it says it. */
const WHY = "the last item is another team's and may take a week";

/** What holds an aborted plan's items, as the session is told it. */
const HELD_WHILE =
	"hold a close only while no change of this hypha's is known to be on a machine of the person's";

aHomeEachCase("quest-names-the-item-");

const place = aRootAndNodeEachCase("quest-names-the-item-quests-", "nti-");

/**
 * A quest of the person's, made and loaded in a session, with a plan
 * drafted and left as its template wrote it: one box, the placeholder.
 */
const quest = async () => {
	const { state, act, row } = theirSession(
		place.root(),
		["You are started for calm water.", "make it so"],
		true,
	);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	await act({ action: "think", kind: "plan", note: "scope" });
	succeeded(await act({ action: "draft", title: "The plan" }));
	const path = state.documentPath ?? "";
	const plan = parseDocumentFrontMatter(read(path))?.frontMatter.id;
	/** Write the plan's work anew as `lines`, under the front matter it has. */
	const write = (...lines: string[]) => {
		const [, front = ""] = /^(---\n[\s\S]*?\n---\n)/.exec(read(path)) ?? [];
		writeFileSync(
			path,
			`${front}\n# The plan\n\n## Work\n\n${lines.join("\n")}\n`,
		);
	};
	const id = state.questId ?? "";
	const concludes = (reason?: string) =>
		act({ action: "conclude", id, ...(reason ? { reason } : {}) });
	/** Abort the plan, as work given up. */
	const aborts = async () =>
		succeeded(
			await act({ action: "retire", scope: "document", reason: "not needed" }),
		);
	/** Keep that it merged the widgets' change 51 onto main a minute before noon. */
	const merged = () =>
		keepStanding(
			ownChangesBeside(stateDir("looks")),
			id,
			"https://github.com/acme/widgets/pull/51",
			{
				state: "merged",
				mergedAt: NOON - MINUTE,
				onTrunk: true,
				base: "main",
				readAt: NOON,
			},
		);
	return {
		state,
		act,
		concludes,
		aborts,
		merged,
		write,
		row,
		id,
		plan: plan ?? "",
		dir: state.questDir ?? "",
	};
};

describe("a conclude of their hypha whose only open box is in a plan that is ended", () => {
	it("goes on where the plan was sporulated with a box left unchecked, and warns of none", async () => {
		const { state, act, concludes, write } = await quest();
		await act({ action: "build" });
		write("- [x] done item", "- [ ] dropped item");
		succeeded(await act({ action: "conclude", scope: "document" }));

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).not.toContain("unchecked");
	});

	it("goes on where the plan was aborted and a change of the hypha's is on their machine, saying the plan was aborted, why and what was delivered", async () => {
		await place.kestrelHolds(NOON, NOON);
		const { state, concludes, aborts, merged, plan, dir } = await quest();
		await aborts();
		merged();

		const sealed = succeeded(await concludes());

		const said = `Its plan ${plan} was aborted with 1 item unchecked: not needed. Delivered in that plan's place, as its record names them on trunk: widgets#51.`;
		expect(state.questStatus).toBe("concluded");
		expect(journeyOf(dir)).toContain(`Autolysed the hypha. ${said}`);
		expect(sealed.message).toContain(
			`${said} Say that in the reply that tells the person of this close.`,
		);
		expect(sealed.message).not.toContain("Warning: primary plan");
	});

	it("is refused where the plan was aborted and nothing the hypha delivered is known to have reached them, and is pointed at regress", async () => {
		const { state, concludes, aborts, row, plan } = await quest();
		await aborts();

		const held = refusal(await concludes());

		expect(held).toContain(
			`it has 1 item of its plan unchecked, so this session's word alone doesn't autolyse it. What is unchecked is item 1 of ${plan}, «_first checklist item_». That plan is aborted, and an aborted plan's items ${HELD_WHILE}, as now: the hypha has not landed. Where its work is given up, \`regress\` it with a \`reason\`, which asks them once. No row is raised for them by this call.`,
		);
		expect(row(), "a row was raised nobody asked for").toBeUndefined();
		expect(state.questStatus).toBe("active");
	});

	it("is refused the same where its one change is merged and not on their machine", async () => {
		await place.kestrelHolds(NOON - 5 * MINUTE, NOON);
		const { state, concludes, aborts, merged } = await quest();
		await aborts();
		merged();

		const held = refusal(await concludes());

		expect(held).toContain("1 item of its plan unchecked");
		expect(held).toContain("That plan is aborted");
		expect(state.questStatus).toBe("active");
	});
});

describe("a conclude of their hypha refused for a live plan's boxes", () => {
	it("names the plan, the first unchecked item by its number and words, and the ways on", async () => {
		const { concludes, write, plan } = await quest();
		write("- [x] Write the cases", "- [ ] Mend the count at its source");

		const held = refusal(await concludes());

		expect(held).toContain(
			`so this session's word alone doesn't autolyse it. What is unchecked is item 2 of ${plan}, «Mend the count at its source»: \`tick\` it where it is done, finish it, or \`abort\` that plan where its work is given up, after which its items ${HELD_WHILE}. No row is raised for them by this call.`,
		);
	});

	it("says how many more there are after the first", async () => {
		const { concludes, write, plan } = await quest();
		write("- [ ] 1. First", "- [ ] 2. Second", "- [ ] 3. Third");

		const held = refusal(await concludes());

		expect(held).toContain(
			`What is unchecked starts at item 1 of ${plan}, «First», with 2 more after it, which \`show\` with that plan's id lists: \`tick\` each that is done, finish the rest, or \`abort\` that plan where its work is given up, after which its items ${HELD_WHILE}.`,
		);
	});

	it("cuts long words short", async () => {
		const { concludes, write } = await quest();
		write(`- [ ] ${"Mend the count at its source ".repeat(10).trim()}`);

		const held = refusal(await concludes());

		expect(held).toContain(
			"«Mend the count at its source Mend the count at its source Mend the count at its…»",
		);
	});

	it("names it too where a reason raises their row, and on that row says only the count", async () => {
		const { concludes, write, row, plan } = await quest();
		write("- [ ] Mend the count at its source");

		const held = refusal(await concludes(WHY));

		expect(held).toContain(
			`doesn't autolyse it. What is unchecked is item 1 of ${plan}, «Mend the count at its source»: `,
		);
		expect(row()?.asked).toContain(
			`autolysing the hypha Calm Water, with 1 item of its plan unchecked; its session says: ${WHY}.`,
		);
		expect(row()?.asked).not.toContain(plan);
		expect(row()?.said).not.toContain(plan);
	});

	it("names no item where what is open is no box of its plan", async () => {
		const { state, concludes, write, id } = await quest();
		write("- [x] done item");
		seedQuest(state, "Under It", { parent: id });

		const held = refusal(await concludes());

		expect(held).toContain("it has 1 hypha it leads still live");
		expect(held).not.toContain("What is unchecked");
	});
});
