/**
 * A merge the mesh tells a repository's network by itself is one line
 * to a cell it names nothing of, from the first and with room to
 * spare; of a change the cell's own quest proposed it is read whole.
 *
 * On 16 December 2,898 of 4,625 messages handed whole in two hours on
 * one machine were such notes, each read in full by every cell working
 * in the repository, and cut only once a cell's hour had no room.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { GLANCE } from "../../../extensions/mesh-workflow/delivery.ts";
import { REPOSITORY_NEWS } from "../../../lib/mesh/attention.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../lib/mesh/looks/own-changes.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import { fixture, fromElsewhere, startSession } from "./support/mesh.ts";

/** The quest the fixture's session has loaded. */
const QUEST = "QEST-20261021-7M6JKG";
const PULL = "https://example.com/acme/widgets/pull/12";

/** Why a message judged another's is cut to a line (attention.ts). */
const ANOTHERS = "about another peer's own work";

/** A session whose folder is a checkout of widgets, so it hears the network. */
async function inWidgets() {
	mkdirSync(join(fixture.root, ".git"));
	writeFileSync(
		join(fixture.root, ".git", "config"),
		'[remote "origin"]\n\turl = https://example.com/acme/widgets.git\n',
	);
	fixture.paths = { ...fixture.paths, looks: join(fixture.root, "looks") };
	return startSession({}, { isIdle: () => false });
}

/** News to the network from `from`, saying `text`. */
function told(from: string, text: string): Message {
	return fromElsewhere({ from, to: ["#repo/widgets"], text });
}

/** What the mesh says of a merge `from` made. */
const landed = (from: string) =>
	told(
		from,
		`${from} landed widgets#12, Count the Widgets Twice. ${PULL} Said by the mesh; feedback to ${from}.`,
	);

/** A word of its own, handed whole, that carries any glance before it. */
const mine = () => told("LUQ49E", "widgets#13 moved what 7M6JKG is changing");

/** What the session's log keeps of its first glance, once it holds one. */
function glance(
	entries: Awaited<ReturnType<typeof startSession>>["entries"],
): Promise<unknown> {
	return vi.waitFor(() => {
		const found = entries.find((entry) => entry.type === GLANCE);
		expect(found, "a glance kept").toBeDefined();
		return found?.data;
	});
}

describe("a merge the mesh told a repository's network", () => {
	it("is one line to a cell it names nothing of, with room to spare", async () => {
		const { sent, entries } = await inWidgets();

		const note = landed("J6OCG0");
		const own = mine();

		expect(await glance(entries)).toMatchObject({
			message: { id: note.id },
			why: ANOTHERS,
		});
		await vi.waitFor(() =>
			expect(sent.at(-1)?.message.content).toContain(own.text),
		);
		expect(sent).toHaveLength(1);
	});

	it("is one line where it was found merged with nobody's word", async () => {
		const { sent, entries } = await inWidgets();

		const note = told(
			"J6OCG0",
			`J6OCG0 found widgets#12, Count the Widgets Twice, merged, and nobody had said it landed. ${PULL} Said by the mesh; feedback to J6OCG0.`,
		);
		const own = mine();

		expect(await glance(entries)).toMatchObject({
			message: { id: note.id },
			why: ANOTHERS,
		});
		await vi.waitFor(() =>
			expect(sent.at(-1)?.message.content).toContain(own.text),
		);
		expect(sent).toHaveLength(1);
	});

	it("is read whole of a change the cell's own quest proposed", async () => {
		const { sent, entries } = await inWidgets();
		keepProposed(ownChangesBeside(join(fixture.root, "looks")), QUEST, [PULL]);

		const note = landed("J6OCG0");

		await vi.waitFor(() =>
			expect(sent.at(-1)?.message.content).toContain(note.text),
		);
		expect(entries.filter((entry) => entry.type === GLANCE)).toEqual([]);
	});

	it("judges a cell's own words to the network as any news there, never as another's merge", async () => {
		const { sent, entries } = await inWidgets();

		const said = told("J6OCG0", "widgets main moved under the gate again");
		const found = fromElsewhere({
			from: "P9R1KI",
			to: ["#repo/widgets"],
			intent: "finding",
			text: "widgets main is red at the gate",
		});

		// A finding is read whole; news naming nothing it holds is a line.
		await vi.waitFor(() =>
			expect(sent.at(-1)?.message.content).toContain(found.text),
		);
		expect(await glance(entries)).toMatchObject({
			message: { id: said.id },
			why: REPOSITORY_NEWS,
		});
	});
});
