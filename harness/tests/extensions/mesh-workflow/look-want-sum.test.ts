/**
 * The want a look raised says where its file's whole lies now: a file
 * written again after its look was laid has another sum, and the want
 * says it in place, so the person's list still holds one look, as old
 * as it was, that opens the file as it stands.
 */

import { createHash } from "node:crypto";
import {
	mkdirSync,
	mkdtempSync,
	realpathSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	forgetLookTeller,
	lookCopiedAgain,
	raiseLook,
} from "../../../extensions/mesh-workflow/look-want.ts";
import {
	createWants,
	LOOK_TEXT_CHARS,
	onWants,
	type WantEvent,
} from "../../../lib/internal/session/wants.ts";
import type { Look } from "../../../lib/mesh/looks/looks.ts";

const QUEST = "QEST-20261211-AB12CD";
const LONG = `# The plan\n\n${"A line of it.\n".repeat(LOOK_TEXT_CHARS / 10)}`;
const SHORT = "# The plan\n\nEvery line of it, to its end.\n";

let root = "";

beforeEach(() => {
	root = realpathSync(mkdtempSync(join(tmpdir(), "look-want-sum-")));
	mkdirSync(join(root, QUEST, "attachments"), { recursive: true });
});

afterEach(() => {
	forgetLookTeller();
	rmSync(root, { recursive: true, force: true });
});

/** The hash a copy of `content` says. */
function hashOf(content: string): string {
	return createHash("sha256").update(content).digest("hex");
}

/** Where the plan lies in the quest's record, under the sum of `content`. */
const place = (content: string) => ({
	quest: QUEST,
	path: "attachments/plan.md",
	sha256: hashOf(content),
});

/** A look at the quest's plan holding `content`, shown for the `raised` time. */
function lookAtPlan(content: string, raised?: number): Look {
	const target = join(root, QUEST, "attachments", "plan.md");
	writeFileSync(target, content);
	return {
		v: 1,
		id: "look-plan",
		at: "2026-12-12T17:00:00.000Z",
		session: "s1",
		kind: "file",
		target,
		title: "The plan",
		why: "",
		state: "waiting",
		...(raised === undefined ? {} : { raised }),
	};
}

/** Fresh wants on a bus, `look` raised on them by a session on the quest. */
function raised(look: Look) {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(0);
	wants.bind(bus);
	raiseLook(
		look,
		() => undefined,
		wants,
		() => true,
		{
			root,
			quest: QUEST,
			mayCopy: () => true,
			mayWrite: () => true,
		},
	);
	return { heard, wants };
}

describe("a look's want told its file's whole lies under another sum", () => {
	it("says the want again with that sum, as old as it was and the same raising", () => {
		const look = lookAtPlan(LONG);
		const { heard, wants } = raised(look);
		const first = heard.at(-1);
		if (!(first && "since" in first)) throw new Error("none stands");
		expect(first.ask?.look?.copy, "as it was laid").toEqual(place(LONG));

		const took = lookCopiedAgain(look, place(`${LONG}more`), wants);

		expect(took, "a want that stood").toBe(true);
		expect(heard).toHaveLength(2);
		expect(heard.at(-1)).toEqual({
			...first,
			ask: {
				...first.ask,
				look: { ...first.ask?.look, copy: place(`${LONG}more`) },
			},
		});
	});

	// Words that go whole need no copy on their want: the launcher
	// opens the words.
	it("gives no place to a want whose words went whole", () => {
		const look = lookAtPlan(SHORT);
		const { heard, wants } = raised(look);

		lookCopiedAgain(look, place(`${SHORT}more`), wants);

		expect(heard).toHaveLength(1);
		const said = heard.at(-1);
		expect(
			said && "ask" in said ? said.ask?.look : undefined,
		).not.toHaveProperty("copy");
	});

	// The want follows its look's record at every tick, so a sum it
	// already says must cost the person's list nothing.
	it("says nothing again where the want already says that sum", () => {
		const look = lookAtPlan(LONG);
		const { heard, wants } = raised(look);

		const took = lookCopiedAgain(look, place(LONG), wants);

		expect(took, "a want that stood").toBe(true);
		expect(heard).toHaveLength(1);
	});

	// Only the sum follows the file: a look's record that names another
	// place never moves a standing want onto it.
	it("leaves a want whose file lies at another place as it was", () => {
		const look = lookAtPlan(LONG);
		const { heard, wants } = raised(look);

		const took = lookCopiedAgain(
			look,
			{ ...place(`${LONG}more`), path: "attachments/other.md" },
			wants,
		);

		expect(took, "a want that stood").toBe(false);
		expect(heard).toHaveLength(1);
	});

	it("answers that none stood where the look raised no want", () => {
		const { heard, wants } = raised(lookAtPlan(LONG));

		const took = lookCopiedAgain(
			{ kind: "file", target: join(root, "other.md") },
			place(`${LONG}more`),
			wants,
		);

		expect(took, "a want that stood").toBe(false);
		expect(heard).toHaveLength(1);
	});

	it("leaves the want of another showing of the look as it was", () => {
		const { heard, wants } = raised(lookAtPlan(LONG, 1));

		const took = lookCopiedAgain(
			{ ...lookAtPlan(LONG, 2) },
			place(`${LONG}more`),
			wants,
		);

		expect(took, "a want that stood").toBe(false);
		expect(heard).toHaveLength(1);
	});
});
