/**
 * A conclude counts no box of a plan that is ended, and one refused
 * for a plan's boxes names the plan and the first of them.
 *
 * On 18 December a hypha the person asked to close was refused its
 * conclude for "1 item of its plan unchecked". The one item was the
 * box a new plan is written with, in a plan already aborted, and the
 * refusal named neither the plan nor the item: its session could not
 * tell what to do, and went round by ticking the box of a plan nobody
 * was working.
 *
 * So a plan that is aborted or sporulated leaves nothing open on its
 * hypha, and a conclude refused for a live plan's boxes says to its
 * session alone which plan it is, the first unchecked item by its
 * number and words, how many more there are, and the three ways on.
 * The row that holds a conclude for the person's word says the
 * count, as it did.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { parseDocumentFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import { seedQuest } from "../../../core/quest/support/quests.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

/** A file's text. */
const read = (path: string) => readFileSync(path, "utf8");

/** Why a session asks for their word, as it says it. */
const WHY = "the last item is another team's and may take a week";

aHomeEachCase("quest-names-the-item-");
afterEach(() => {
	forgetNoPerson();
	vi.restoreAllMocks();
});

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "quest-names-the-item-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/**
 * A quest of the person's, made and loaded in a session, with a plan
 * drafted and left as its template wrote it: one box, the placeholder.
 */
const quest = async () => {
	const { state, act, row } = theirSession(root, ["make it so"], true);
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
	return { state, act, concludes, write, row, id, plan: plan ?? "" };
};

describe("a conclude of their hypha whose only open box is in a plan that is ended", () => {
	it("goes on where the plan was aborted with the box it was made with", async () => {
		const { state, act, concludes } = await quest();
		succeeded(
			await act({ action: "retire", scope: "document", reason: "not needed" }),
		);

		expect(await concludes()).toMatchObject({ ok: true });
		expect(state.questStatus).toBe("concluded");
	});

	it("goes on where the plan was sporulated with a box left unchecked, and warns of none", async () => {
		const { state, act, concludes, write } = await quest();
		await act({ action: "build" });
		write("- [x] done item", "- [ ] dropped item");
		succeeded(await act({ action: "conclude", scope: "document" }));

		const sealed = succeeded(await concludes());

		expect(state.questStatus).toBe("concluded");
		expect(sealed.message).not.toContain("unchecked item");
	});
});

describe("a conclude of their hypha refused for a live plan's boxes", () => {
	it("names the plan, the first unchecked item by its number and words, and the ways on", async () => {
		const { concludes, write, plan } = await quest();
		write("- [x] Write the cases", "- [ ] Mend the count at its source");

		const held = refusal(await concludes());

		expect(held).toContain(
			"it has 1 item of its plan unchecked, so this session's word alone doesn't autolyse it.",
		);
		expect(held).toContain(
			`so this session's word alone doesn't autolyse it. What is unchecked is item 2 of ${plan}, «Mend the count at its source»: \`tick\` it where it is done, finish it, or \`abort\` that plan where its work is given up, which leaves none of its items open. No row is raised for them by this call.`,
		);
	});

	it("says how many more there are after the first", async () => {
		const { concludes, write, plan } = await quest();
		write("- [ ] 1. First", "- [ ] 2. Second", "- [ ] 3. Third");

		const held = refusal(await concludes());

		expect(held).toContain(
			`What is unchecked starts at item 1 of ${plan}, «First», with 2 more after it, which \`show\` with that plan's id lists: \`tick\` each that is done, finish the rest, or \`abort\` that plan where its work is given up, which leaves none of its items open.`,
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
