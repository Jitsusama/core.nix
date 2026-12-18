/**
 * A quest of the person's is held for their word by whichever road a
 * session closes it, and a session that puts one down takes its row
 * with it.
 *
 * On 16 December a session's conclude of the person's hypha was held
 * on a row, «Conclude It / Keep It Open». The session put the hypha
 * down and concluded it by id: a close by id read no asker and no
 * row, so the hypha closed on no word of theirs and the row stood on
 * over it. So a close by id reads each quest as a close by its own
 * session does, under the same act, and a session that puts a quest
 * down lowers the row it raised for it, since it no longer holds
 * what an answer would close.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { clearReviewProviders } from "../../../../lib/core/review/index.ts";
import { writeKeptRows } from "../../../../lib/guardian/kept-rows.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { forgetNoPerson } from "../../../../lib/internal/session/no-person.ts";
import { questAddress } from "../../../../lib/mesh/address.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import { registerDraftProvider } from "../../../support/stub-provider.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { succeeded } from "../_helpers.ts";
import { theirSession } from "../support/their-session.ts";

/** What a verb answered, as a refusal says it: nothing where it went. */
const refusal = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? "" : result.guidance;

/** What a verb answered where it went: nothing where it was refused. */
const said = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? result.message : "";

aHomeEachCase("close-by-id-");
afterEach(() => {
	forgetNoPerson();
	vi.restoreAllMocks();
	clearReviewProviders();
});

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "close-by-id-quests-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** Why a session asks for their word. */
const WHY = "what is open is another team's to close";

/**
 * A quest of the person's, made in a session whose log holds a line
 * of theirs, with one item of its plan unchecked unless `open` says
 * not, and then put down: what the session asks of it by id from
 * there on, and how its record stands.
 */
const putDown = async (open = true) => {
	const { state, act, row, picks, startsAgain } = theirSession(
		root,
		["make it so"],
		true,
	);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	const readme = join(state.questDir ?? "", "README.md");
	await act({ action: "think", kind: "plan", note: "scope" });
	await act({ action: "draft", title: "The plan" });
	const plan = state.documentPath ?? "";
	const writes = (item: string) =>
		writeFileSync(plan, `# The plan\n\n## Work\n${item}\n`);
	writes(open ? "- [ ] open item" : "- [x] done item");
	const status = () =>
		/^status: "?(\w+)"?$/mu.exec(readFileSync(readme, "utf8"))?.[1];
	const concludes = () => act({ action: "conclude", id, reason: WHY });
	const retires = () =>
		act({ action: "retire", id, reason: "no longer wanted" });
	const putsDown = () => act({ action: "unload" });
	return {
		state,
		act,
		id,
		readme,
		writes,
		status,
		concludes,
		retires,
		putsDown,
		row,
		picks,
		startsAgain,
	};
};

describe("a quest of the person's, closed by id from a session that put it down", () => {
	it("is held on a row where its plan has an item unchecked, and stays open", async () => {
		const { concludes, putsDown, status, row } = await putDown();
		succeeded(await putsDown());

		const held = refusal(await concludes());

		expect(held).toContain("1 item of its plan unchecked");
		expect(held).toContain("The autolyse is held on a row in their launcher");
		expect(held, "the mark for no is said once").toMatch(/^⊘ The person/);
		expect(status()).toBe("active");
		expect(row()?.said).toContain("autolysing the hypha Calm Water");
	});

	it("concludes by the same call on their yes to that row", async () => {
		const { concludes, putsDown, status, row, picks } = await putDown();
		succeeded(await putsDown());
		await concludes();

		expect(picks("Autolyse It"), "the pick was taken").toBe(true);

		expect(await concludes()).toMatchObject({ ok: true });
		expect(status()).toBe("concluded");
		expect(row(), "the row stood on over a quest concluded").toBeUndefined();
	});

	it("is held at a retire, whatever stands open", async () => {
		const { retires, putsDown, status, row } = await putDown(false);
		succeeded(await putsDown());

		const held = refusal(await retires());

		expect(held).toContain("The regress is held on a row in their launcher");
		expect(status()).toBe("active");
		expect(row()?.ask?.choices.map((one) => one.label)).toEqual([
			"Regress It",
			"Keep It Open",
		]);
	});

	// A retire by id closes the quest's drafts as its own session's
	// does, so the row their yes answers says so by either road.
	it("says on the row that holds a retire how many drafts of theirs close with it", async () => {
		const { id, retires, putsDown, row } = await putDown(false);
		keepProposed(ownChangesBeside(stateDir("looks")), id, [
			"https://github.com/acme/widgets/pull/61",
		]);
		const closed = registerDraftProvider({ writer: "wren" });
		succeeded(await putsDown());

		refusal(await retires());

		expect(row()?.said).toContain(
			"regressing the hypha Calm Water, and closing 1 draft of yours that nobody else touched",
		);
		expect(closed, "a held retire closed a draft").toEqual([]);
	});

	it("stays open where they answered Keep It Open before it was put down", async () => {
		const { concludes, putsDown, status, picks } = await putDown();
		await concludes();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);
		succeeded(await putsDown());

		const again = refusal(await concludes());

		expect(again).toContain('The person answered "Keep It Open"');
		expect(status()).toBe("active");
	});

	it("concludes on no word once what was open is closed, and its row is lowered", async () => {
		const { concludes, putsDown, writes, status, row } = await putDown();
		succeeded(await putsDown());
		await concludes();
		expect(row(), "no row was raised").toBeDefined();
		writes("- [x] open item");

		expect(await concludes()).toMatchObject({ ok: true });

		expect(status()).toBe("concluded");
		expect(row(), "the row stood on over a quest concluded").toBeUndefined();
	});

	it("is held alone in a list, whose other quests close", async () => {
		const { act, id, putsDown, status } = await putDown();
		succeeded(await putsDown());
		const made = succeeded(await act({ action: "create", title: "A Cell's" }));
		const cells = String(made.details?.id);
		const path = String((made.details as { path: string }).path);
		writeFileSync(
			path,
			readFileSync(path, "utf8").replace(
				/^asker: .*$/mu,
				`asker: "${questAddress(id)}"`,
			),
		);
		succeeded(await act({ action: "unload" }));

		const swept = said(
			await act({ action: "conclude", id: `${id},${cells}`, reason: WHY }),
		);

		expect(swept).toContain(
			"Held 1 hypha for the person's word, not concluded:",
		);
		expect(swept).toContain(`${id}: `);
		expect(swept).toContain("1 item of its plan unchecked");
		expect(swept).toContain("This call raised 1 row for the person's word.");
		expect(status()).toBe("active");
		expect(readFileSync(path, "utf8")).toMatch(/^status: "?concluded"?$/mu);
	});

	it.each([
		{ answered: "a row that waits", left: false, says: "waits on a row" },
		{ answered: "Keep It Open", left: true, says: '"Keep It Open"' },
	])(
		"is refused where another session holds its close on $answered",
		async ({ left, says }) => {
			const { id, concludes, putsDown, status, row } = await putDown(false);
			succeeded(await putsDown());
			writeKeptRows("another-session", [
				{
					key: `seal:conclude:${id}`,
					what: "autolysing the hypha Calm Water, with 1 thing waiting on you",
					at: Date.now(),
					typed: false,
					yes: "Autolyse It",
					leave: "Keep It Open",
					...(left ? { left: true as const } : {}),
				},
			]);

			const held = refusal(await concludes());

			expect(held).toContain("the hypha Calm Water");
			expect(held).toContain("another session");
			expect(held).toContain(says);
			expect(
				held.includes("extend the hypha and close it there"),
				"only a row that waits may be one an ended session left",
			).toBe(!left);
			expect(status()).toBe("active");
			expect(
				row(),
				"a second row was raised for the same close",
			).toBeUndefined();
		},
	);
});

describe("a cell's quest, closed by id from a session the person wrote in", () => {
	/** A cell's quest with an item of its plan unchecked, made in a session of its own. */
	const aCells = async () => {
		const { state, act } = theirSession(root, [], true);
		succeeded(await act({ action: "create", title: "A Cell's" }));
		const id = state.questId ?? "";
		const readme = join(state.questDir ?? "", "README.md");
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		writeFileSync(
			state.documentPath ?? "",
			"# The plan\n\n## Work\n- [ ] open item\n",
		);
		const was = readFileSync(readme, "utf8");
		writeFileSync(
			readme,
			was.replace(
				/^---\n/u,
				`---\nasker: "${questAddress("QEST-20260101-ABOVE1")}"\n`,
			),
		);
		const status = () =>
			/^status: "?(\w+)"?$/mu.exec(readFileSync(readme, "utf8"))?.[1];
		return { id, status };
	};

	// Their line in a session that only names the quest is no line in
	// the quest's session: a sweep from their own window would else hold
	// every cell's quest it names.
	it("closes on the session's word where that session was never on it", async () => {
		const { id, status } = await aCells();
		const { act, row } = theirSession(root, ["sweep what is done"], true);

		const swept = await act({ action: "conclude", id, reason: WHY });

		expect(swept).toMatchObject({ ok: true });
		expect(status()).toBe("concluded");
		expect(row(), "a row rose for a cell's quest").toBeUndefined();
	});
});

describe("a session that puts down a quest whose close it held for their word", () => {
	it("lowers the row it raised and is told so, and no start raises it again", async () => {
		const { concludes, putsDown, row, startsAgain } = await putDown();
		await concludes();
		expect(row(), "no row was raised").toBeDefined();

		const put = said(await putsDown());

		expect(put).toContain(
			"The row this session raised for the person's word on its conclude is lowered",
		);
		expect(
			row(),
			"the row stood on in a session off its quest",
		).toBeUndefined();
		expect(
			startsAgain().row(),
			"the row came back at the next start",
		).toBeUndefined();
	});

	it("leaves their Keep It Open as their answer, and says so", async () => {
		const { concludes, putsDown, picks } = await putDown();
		await concludes();
		expect(picks("Keep It Open"), "the pick was taken").toBe(true);

		const put = said(await putsDown());

		expect(put).toContain(
			'The person answered "Keep It Open" on the row for its conclude: that stays their answer',
		);
	});

	// The same row would stand on by any verb that leaves the session
	// off its quest.
	it("lowers the row where it takes up another quest in its place", async () => {
		const { act, id, concludes, row } = await putDown();
		const other = succeeded(
			await act({ action: "create", title: "Still Water" }),
		);
		succeeded(await act({ action: "load", id }));
		await concludes();
		expect(row(), "no row was raised").toBeDefined();

		const took = said(
			await act({ action: "load", id: String(other.details?.id) }),
		);

		expect(took).toContain(
			"The row this session raised for the person's word on its conclude is lowered",
		);
		expect(
			row(),
			"the row stood on in a session off its quest",
		).toBeUndefined();
	});

	it("says nothing of a row where it held none", async () => {
		const { putsDown } = await putDown();

		const put = said(await putsDown());

		expect(put).toMatch(/Nothing else of the hypha changed\.$/u);
	});
});
