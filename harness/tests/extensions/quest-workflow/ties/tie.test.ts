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

	it("refuses a hypha nothing here holds a record of", async () => {
		const own = await made("The Words");

		const why = refused(
			await run({ action: "tie", id: own.id, ref: "draws:ZZZZZZ" }),
		).guidance;

		expect(why).toContain("names no hypha this machine holds a record of");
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
