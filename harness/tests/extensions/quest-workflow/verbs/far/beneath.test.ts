/**
 * What a session names beneath a hypha this machine keeps, through the
 * tool's `show` as a session calls it: the list of what the hypha
 * attaches, one attachment, and a document of it, each read from the
 * machine's own files in the form a hypha another machine keeps is
 * read in, its node asked nothing.
 */

import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../../extensions/quest-workflow/transitions.ts";
import { tagOf } from "../../../../../lib/core/quest/said.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../../../lib/mesh/worker-socket.ts";
import { displayPath } from "../../../../../lib/ui/path.ts";
import { fakePi } from "../../../../support/fake-pi.ts";
import { caseFolder, refused, succeeded } from "../../_helpers.ts";

const folder = caseFolder("beneath-");

const CHART = "# A Chart\n\n## Bars\n\nThree bars.\n";
const LONG = [
	"# Notes",
	"",
	"## Kept",
	"",
	"The seat stays.",
	"",
	"## Filler",
	"",
	"word ".repeat(6_000),
	"",
].join("\n");

/**
 * A hypha this machine keeps, attaching a chart, a count a folder
 * down and long notes, with a plan of its own; and the tool's `show`.
 */
async function kept() {
	const state = createQuestState({ questsRoot: join(folder.root, "quests") });
	const run = (params: Parameters<typeof handle>[3]) =>
		handle(state, fakePi(), folder.ctx(), params);
	succeeded(await run({ action: "create", title: "Keep Every Cell Moving" }));
	const id = state.questId ?? "";
	const dir = state.questDir ?? "";
	succeeded(await run({ action: "think", kind: "plan", note: "the order" }));
	succeeded(await run({ action: "draft", title: "The Order of Work" }));
	const plan = state.documentId ?? "";
	const attachments = join(dir, "attachments");
	mkdirSync(join(attachments, "runs"), { recursive: true });
	writeFileSync(join(attachments, "chart.md"), CHART);
	writeFileSync(join(attachments, "runs", "counts.json"), '{"runs": 3}\n');
	writeFileSync(join(attachments, "long-notes.md"), LONG);
	const show = (below: string, more: { title?: string } = {}) =>
		run({ action: "show", id: `${id}/${below}`, ...more });
	return { state, run, show, id, dir, plan, attachments };
}

describe("the attachments of a hypha this machine keeps", () => {
	it("are listed by the call that lists a far hypha's, each with its size and how it is shown", async () => {
		const { show, id, attachments } = await kept();

		const listed = succeeded(await show("attachments"));

		expect(listed.message.split("\n")).toEqual(
			expect.arrayContaining([
				expect.stringMatching(
					new RegExp(
						`^${id} attaches \\d+ files, kept on this machine under ${displayPath(attachments)}, with their sizes in bytes:$`,
						"u",
					),
				),
				`- attachments/chart.md (${CHART.length}): show it with id ${id}/attachments/chart.md`,
				`- attachments/runs/counts.json (12): show it with id ${id}/attachments/runs/counts.json`,
			]),
		);
		expect(listed.details).toMatchObject({
			hypha: id,
			readOnly: true,
			folder: attachments,
			attached: expect.arrayContaining([
				{ name: "attachments/chart.md", bytes: CHART.length },
			]),
		});
	});

	it("are listed for a hypha named by its tag", async () => {
		const { run, id } = await kept();

		const listed = succeeded(
			await run({ action: "show", id: `${tagOf(id)}/attachments` }),
		);

		expect(listed.message).toContain(
			`show it with id ${id}/attachments/chart.md`,
		);
	});

	it("counts apart a file whose name the call couldn't be given", async () => {
		const { show, attachments } = await kept();
		writeFileSync(join(attachments, "two words.md"), "x");

		const listed = succeeded(await show("attachments"));

		expect(listed.message).not.toContain("two words.md");
		expect(listed.message).toContain(
			"- and 1 more, not named here: read them as files under that folder.",
		);
	});

	it("asks no node, in a room whose node answers nothing", async () => {
		vi.stubEnv(WORKER_SOCKET_VARIABLE, join(folder.root, "no-node.sock"));
		const { show, id } = await kept();

		succeeded(await show("attachments"));
		const none = refused(await show("attachments/absent.md"));

		expect(none.guidance).toBe(
			`⊘ ${id} is kept on this machine and attaches no file attachments/absent.md, or one reached only through a link. \`show\` with id ${id}/attachments lists what it attaches.`,
		);
	});
});

describe("one attachment of a hypha this machine keeps", () => {
	it("is said whole where it is short, with where its file is", async () => {
		const { show, id, attachments } = await kept();

		const shown = succeeded(await show("attachments/chart.md"));

		expect(shown.message).toBe(
			[
				`attachments/chart.md of ${id}, ${CHART.length} bytes, kept on this machine at ${displayPath(join(attachments, "chart.md"))}:`,
				"",
				CHART,
			].join("\n"),
		);
		expect(shown.details).toMatchObject({
			hypha: id,
			path: join(attachments, "chart.md"),
			text: CHART,
		});
	});

	it("is outlined where it is long, and read by one section", async () => {
		const { show, id } = await kept();

		const outline = succeeded(await show("attachments/long-notes.md"));
		const section = succeeded(
			await show("attachments/long-notes.md", { title: "Kept" }),
		);

		expect(outline.message).toContain(`${id}/attachments/long-notes.md: Notes`);
		expect(outline.message).toContain("- Filler (");
		expect(outline.message).not.toContain("word word");
		expect(section.message).toContain("The seat stays.");
	});

	it("is refused with its path where it is no text", async () => {
		const { show, id, attachments } = await kept();
		writeFileSync(
			join(attachments, "shot.png"),
			Buffer.from([0x89, 0x50, 0, 1]),
		);

		const answer = refused(await show("attachments/shot.png"));

		expect(answer.guidance).toBe(
			`⊘ attachments/shot.png of ${id} is 4 bytes and no text: read it as a file at ${displayPath(join(attachments, "shot.png"))}.`,
		);
	});

	it("is not read through a link out of the hypha's folder", async () => {
		const { show, attachments } = await kept();
		writeFileSync(join(folder.root, "outside.md"), "elsewhere\n");
		symlinkSync(join(folder.root, "outside.md"), join(attachments, "link.md"));

		const answer = refused(await show("attachments/link.md"));

		expect(answer.guidance).toContain("attaches no file attachments/link.md");
	});
});

describe("anything else beneath a hypha this machine keeps", () => {
	it("reads a document of the hypha as its id alone reads it", async () => {
		const { run, show, plan } = await kept();

		const beneath = succeeded(await show(plan));
		const alone = succeeded(await run({ action: "show", id: plan }));

		expect(beneath.message).toBe(alone.message);
		expect(beneath.message).toContain(`${plan}: The Order of Work`);
	});

	it("refuses a document another hypha holds", async () => {
		const { run, id, plan } = await kept();
		const made = succeeded(
			await run({ action: "create", title: "Another Hypha" }),
		);
		const other = String(made.details?.id);

		const answer = refused(
			await run({ action: "show", id: `${other}/${plan}` }),
		);

		expect(other).not.toBe(id);
		expect(answer.guidance).toBe(
			`⊘ ${other} is kept on this machine and holds no document ${plan}. \`show\` with id ${other} lists its documents.`,
		);
	});

	it("says what is read beneath a hypha where the name is none of it", async () => {
		const { show, id } = await kept();

		const answer = refused(await show("notes/../README.md"));

		expect(answer.guidance).toBe(
			`⊘ ${id} is kept on this machine and holds nothing read as notes/../README.md. Beneath a hypha, \`show\` reads a document by its id, \`attachments\` for the list of what it attaches, or one of those by the name the list gives.`,
		);
	});
});
