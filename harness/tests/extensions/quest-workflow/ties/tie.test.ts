/**
 * A hypha's ties to other hyphae, driven through the tool's dispatch
 * against a store of its own.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { auditQuestRecord } from "../../../../lib/core/internal/quest/record-audit.ts";
import { tagOf } from "../../../../lib/core/quest/said.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import {
	createEnvGuard,
	fakeCtx,
	journeyOf,
	refused,
	succeeded,
} from "../_helpers.ts";

let tmpRoot: string;
let state: ReturnType<typeof createQuestState>;

const envGuard = createEnvGuard();
beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "tie-"));
	state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
});
afterEach(() => {
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

/** Run one act of the tool against the store. */
function run(params: Parameters<typeof handle>[3]) {
	return handle(state, fakePi(), fakeCtx(tmpRoot), params);
}

/** A hypha made with `title`: its id, its tag and its folder. */
async function made(title: string) {
	const created = await run({ action: "create", title });
	if (!created.ok) throw new Error(created.guidance);
	const { id, path } = created.details as { id: string; path: string };
	return { id, tag: tagOf(id) ?? id, dir: dirname(path) };
}

/** A hypha another machine keeps, which no record here names. */
const FAR = "QEST-20261205-85PKB2";
const FAR_TAG = "85PKB2";

/** How a tie to a hypha with no record here is said: kept, never broken. */
const UNREAD = "kept and unread here: this machine holds no record of it";

describe("tie", () => {
	it("keeps a tie on the hypha this session extends, by the other's record id", async () => {
		const fed = await made("The Web");
		const own = await made("The Words");
		await run({ action: "load", id: own.id });

		const said = succeeded(
			await run({ action: "tie", ref: `nourishes:${fed.tag}` }),
		).message;

		expect(said).toContain(`${own.tag} now nourishes ${fed.tag}.`);
		const readme = readFileSync(join(own.dir, "README.md"), "utf8");
		expect(readme).toContain("cause: nourishes");
		expect(readme).toContain(`to: ${fed.id}`);
		expect(journeyOf(own.dir)).toContain(`Tied: it nourishes ${fed.tag}.`);
	});

	it("keeps several ties from one list, and says one already held", async () => {
		const web = await made("The Web");
		const node = await made("The Node");
		const own = await made("The Words");
		const ref = `nourishes:${web.id}, draws:${node.tag}`;

		succeeded(await run({ action: "tie", id: own.id, ref }));
		const again = succeeded(
			await run({ action: "tie", id: own.id, ref }),
		).message;

		expect(again).toContain("already nourishes");
		const readme = readFileSync(join(own.dir, "README.md"), "utf8");
		expect(readme.match(/cause: /gu)).toHaveLength(2);
	});

	it("says a hypha's ties where show says how it stands", async () => {
		const web = await made("The Web");
		const own = await made("The Words");
		await run({ action: "tie", id: own.id, ref: `fuses:${web.tag}` });
		await run({ action: "load", id: own.id });

		const shown = succeeded(await run({ action: "show" })).message;

		expect(shown).toContain(`ties: fused with ${web.tag}`);
	});

	it("reads the web around a hypha from both ends", async () => {
		const web = await made("The Web");
		const node = await made("The Node");
		const own = await made("The Words");
		await run({ action: "tie", id: own.id, ref: `nourishes:${web.tag}` });
		await run({ action: "tie", id: node.id, ref: `draws:${web.tag}` });
		await run({ action: "tie", id: web.id, ref: `fuses:${node.tag}` });

		const said = succeeded(await run({ action: "tie", id: web.id })).message;

		expect(said).toContain(`${web.tag}'s ties:`);
		expect(said).toContain(`fused with ${node.tag}`);
		expect(said).toContain(`${own.tag} nourishes it`);
		expect(said).toContain(`${node.tag} draws from it`);
	});

	it("says the hypha a ramus branched from among its ties", async () => {
		const web = await made("The Web");
		const branch = await run({
			action: "create",
			title: "A Branch",
			kind: "subquest",
			parent: web.id,
		});
		if (!branch.ok) throw new Error(branch.guidance);
		const { id } = branch.details as { id: string };

		const said = succeeded(await run({ action: "tie", id })).message;

		expect(said).toContain(`branched from ${web.tag}`);
	});

	it("says so where a hypha is tied to none and none to it", async () => {
		const own = await made("The Words");

		const said = succeeded(await run({ action: "tie", id: own.id })).message;

		expect(said).toContain(`${own.tag} is tied to no hypha`);
	});

	it("refuses a cause it doesn't know, naming the ones it does", async () => {
		const web = await made("The Web");
		const own = await made("The Words");

		const why = refused(
			await run({ action: "tie", id: own.id, ref: `commands:${web.tag}` }),
		).guidance;

		expect(why).toContain("names no cause");
		expect(why).toContain("fuses, nourishes or draws");
	});

	it("refuses a bare tag no record here has, asking for the long id", async () => {
		const own = await made("The Words");

		const why = refused(
			await run({ action: "tie", id: own.id, ref: "draws:ZZZZZZ" }),
		).guidance;

		expect(why).toContain(
			"this machine holds no record of a hypha tagged ZZZZZZ",
		);
		expect(why).toContain("Name it by its whole long id");
		expect(readFileSync(join(own.dir, "README.md"), "utf8")).not.toContain(
			"ties:",
		);
	});

	it("refuses what is neither a tag nor a hypha's long id", async () => {
		const own = await made("The Words");

		for (const named of ["PLAN-20261205-85PKB2", "QEST-2026-85PKB2", "web"]) {
			const why = refused(
				await run({ action: "tie", id: own.id, ref: `draws:${named}` }),
			).guidance;

			expect(why).toContain(`"draws:${named}" names no hypha`);
			expect(why).toContain("Name each tie in `ref`");
		}
	});

	it("keeps a tie to a hypha no record here names, by its whole long id", async () => {
		const own = await made("The Words");

		const said = succeeded(
			await run({ action: "tie", id: own.id, ref: `nourishes:${FAR}` }),
		).message;

		expect(said).toContain(`${own.tag} now nourishes ${FAR_TAG}.`);
		expect(said).toContain(`This machine holds no record of ${FAR}`);
		expect(said).toContain("`untie` with the same long id takes it off");
		const readme = readFileSync(join(own.dir, "README.md"), "utf8");
		expect(readme).toContain("cause: nourishes");
		expect(readme).toContain(`to: ${FAR}`);
		expect(journeyOf(own.dir)).toContain(`Tied: it nourishes ${FAR_TAG}.`);
	});

	it("says nothing of a missing record where every hypha named has one", async () => {
		const web = await made("The Web");
		const own = await made("The Words");

		const said = succeeded(
			await run({ action: "tie", id: own.id, ref: `draws:${web.id}` }),
		).message;

		expect(said).not.toContain("holds no record");
	});

	it("says a tie already kept to a hypha no record here names", async () => {
		const own = await made("The Words");
		const ref = `nourishes:${FAR}`;
		await run({ action: "tie", id: own.id, ref });

		const again = succeeded(
			await run({ action: "tie", id: own.id, ref }),
		).message;

		expect(again).toContain(`already nourishes ${FAR_TAG}`);
		const readme = readFileSync(join(own.dir, "README.md"), "utf8");
		expect(readme.match(/cause: /gu)).toHaveLength(1);
	});

	it("says such a tie as kept and unread here, where a hypha is shown", async () => {
		const web = await made("The Web");
		const own = await made("The Words");
		const ref = `fuses:${web.tag}, nourishes:${FAR}`;
		await run({ action: "tie", id: own.id, ref });

		const shown = succeeded(await run({ action: "show", id: own.id })).message;

		expect(shown).toContain(
			`ties: fused with ${web.tag}, nourishes ${FAR_TAG} (${UNREAD})`,
		);
	});

	it("says such a tie as kept and unread here, in the web around a hypha", async () => {
		const web = await made("The Web");
		const own = await made("The Words");
		const ref = `fuses:${web.tag}, nourishes:${FAR}`;
		await run({ action: "tie", id: own.id, ref });

		const said = succeeded(await run({ action: "tie", id: own.id })).message;

		expect(said).toContain(`  fused with ${web.tag}\n`);
		expect(said).toContain(`  nourishes ${FAR_TAG} (${UNREAD})`);
		expect(said).not.toMatch(/broken|missing|gone/u);
	});

	it("leaves a hypha that keeps such a tie in shape, and lets it seal", async () => {
		const own = await made("The Words");
		await run({ action: "tie", id: own.id, ref: `nourishes:${FAR}` });

		const audit = auditQuestRecord(own.dir);
		const sealed = await run({
			action: "conclude",
			id: own.id,
			reason: "landed",
		});

		expect(audit).toMatchObject({ strays: [], broken: [], attachments: [] });
		succeeded(sealed);
		const readme = readFileSync(join(own.dir, "README.md"), "utf8");
		expect(readme).toContain("status: concluded");
		expect(readme).toContain(`to: ${FAR}`);
	});

	it("refuses to tie a hypha to itself", async () => {
		const own = await made("The Words");

		const why = refused(
			await run({ action: "tie", id: own.id, ref: `fuses:${own.tag}` }),
		).guidance;

		expect(why).toContain("is the hypha itself");
	});
});

describe("untie", () => {
	it("takes off the tie named and leaves the rest", async () => {
		const web = await made("The Web");
		const own = await made("The Words");
		await run({
			action: "tie",
			id: own.id,
			ref: `nourishes:${web.tag}, fuses:${web.tag}`,
		});

		const said = succeeded(
			await run({ action: "untie", id: own.id, ref: `fuses:${web.tag}` }),
		).message;

		expect(said).toContain(`${own.tag} no longer fused with ${web.tag}.`);
		const readme = readFileSync(join(own.dir, "README.md"), "utf8");
		expect(readme).toContain("cause: nourishes");
		expect(readme).not.toContain("cause: fuses");
	});

	it("leaves no key behind once the last tie is off", async () => {
		const web = await made("The Web");
		const own = await made("The Words");
		const ref = `draws:${web.tag}`;
		await run({ action: "tie", id: own.id, ref });

		succeeded(await run({ action: "untie", id: own.id, ref }));

		expect(readFileSync(join(own.dir, "README.md"), "utf8")).not.toContain(
			"ties:",
		);
	});

	it("takes off a tie to a hypha no record here names, by its long id", async () => {
		const own = await made("The Words");
		const ref = `nourishes:${FAR}`;
		await run({ action: "tie", id: own.id, ref });

		const said = succeeded(
			await run({ action: "untie", id: own.id, ref }),
		).message;

		expect(said).toContain(`${own.tag} no longer nourishes ${FAR_TAG}.`);
		expect(readFileSync(join(own.dir, "README.md"), "utf8")).not.toContain(
			"ties:",
		);
		expect(journeyOf(own.dir)).toContain(
			`Untied: it no longer nourishes ${FAR_TAG}.`,
		);
	});

	it("takes such a tie off by the tag its own record keeps it under", async () => {
		const own = await made("The Words");
		await run({ action: "tie", id: own.id, ref: `nourishes:${FAR}` });

		const said = succeeded(
			await run({
				action: "untie",
				id: own.id,
				ref: `nourishes:${FAR_TAG}`,
			}),
		).message;

		expect(said).toContain(`${own.tag} no longer nourishes ${FAR_TAG}.`);
	});

	it("says no such tie was kept of a tag neither it nor a record has", async () => {
		const own = await made("The Words");

		const said = succeeded(
			await run({ action: "untie", id: own.id, ref: "draws:ZZZZZZ" }),
		).message;

		expect(said).toContain(`${own.tag} kept no tie that draws from ZZZZZZ.`);
	});

	it("says so where no such tie was kept", async () => {
		const web = await made("The Web");
		const own = await made("The Words");

		const said = succeeded(
			await run({ action: "untie", id: own.id, ref: `draws:${web.tag}` }),
		).message;

		expect(said).toContain("kept no tie that draws from");
	});

	it("refuses with no tie named", async () => {
		const own = await made("The Words");

		expect(
			refused(await run({ action: "untie", id: own.id })).guidance,
		).toContain("Name each tie in `ref`");
	});
});
