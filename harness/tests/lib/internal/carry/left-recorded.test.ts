/**
 * What `pi-carry left` says of a session gone by the record this
 * machine wrote of its carry (lib/internal/carry/left.ts,
 * left-record.ts): whether everything it needs is elsewhere, what it
 * lacks, and that it arrived where a machine left for another than
 * home holds no word home of it.
 */

import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { leftHere } from "../../../../lib/internal/carry/left.ts";
import {
	arrived,
	done,
	HERE,
	LEFT,
	NOW,
	QUEST,
	SESSION,
	saidHome,
	stampOf,
	writtenAt,
} from "./support/failed-carry.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** What is said of the one session `workspaces` holds. */
const left = (workspaces: string) =>
	leftHere({ workspaces, sessions: undefined, here: HERE, now: NOW });

/** This machine's record of the session's carry stamped `carry`, as `over` says it. */
function recorded(
	workspaces: string,
	carry: number,
	over: Record<string, unknown>,
): void {
	writtenAt(
		join(workspaces, QUEST, "handover", HERE, `${SESSION}.left.json`),
		carry + 120_000,
		JSON.stringify({
			session: SESSION,
			hypha: QUEST,
			at: stampOf(carry + 120_000),
			carry: stampOf(carry),
			...over,
		}),
	);
}

/** The line of a session in flight since {@link LEFT}. */
const FLIGHT = {
	session: SESSION,
	left: "flight",
	quests: [QUEST],
	at: new Date(LEFT).toISOString(),
};

describe("what a session gone says by this machine's record of its carry", () => {
	it("says yes, where it landed and whole, with no word home of it", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);
		recorded(workspaces, LEFT, {
			to: "tern",
			arrived: stampOf(LEFT + 60_000),
			whole: true,
			lacks: [],
		});

		expect(left(workspaces)).toEqual({
			lines: [{ ...FLIGHT, left: "yes", to: "tern", whole: true }],
			unread: [],
		});
	});

	it("says what a record that isn't whole lacks", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);
		saidHome(workspaces, LEFT + 60_000, { whole: true });
		recorded(workspaces, LEFT, {
			to: "kestrel",
			arrived: stampOf(LEFT + 60_000),
			whole: false,
			lacks: ["1 path of its scratch stayed here and is needed: big/ (larger)"],
		});

		expect(left(workspaces)).toEqual({
			lines: [
				{
					...FLIGHT,
					left: "yes",
					to: "kestrel",
					whole: false,
					lacks: [
						"1 path of its scratch stayed here and is needed: big/ (larger)",
					],
				},
			],
			unread: [],
		});
	});

	it("stays in flight, and not whole, by a record that read no landing", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);
		recorded(workspaces, LEFT, {
			whole: false,
			lacks: ["No word of its landing has reached this machine."],
		});

		expect(left(workspaces)).toEqual({
			lines: [
				{
					...FLIGHT,
					whole: false,
					lacks: ["No word of its landing has reached this machine."],
				},
			],
			unread: [],
		});
	});

	it("says nothing by the record of an earlier carry than the done file that stands", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);
		recorded(workspaces, LEFT - 3_600_000, {
			to: "tern",
			arrived: stampOf(LEFT - 3_500_000),
			whole: true,
			lacks: [],
		});

		expect(left(workspaces)).toEqual({ lines: [FLIGHT], unread: [] });
	});

	it("says no of one that came back, whatever its record says", () => {
		const workspaces = folder(made, "workspaces");
		done(workspaces, LEFT);
		recorded(workspaces, LEFT, {
			to: "tern",
			arrived: stampOf(LEFT + 60_000),
			whole: true,
			lacks: [],
		});
		arrived(workspaces, LEFT + 300_000);

		expect(left(workspaces).lines).toEqual([
			{ session: SESSION, left: "no", why: "it came back, or ran here since" },
		]);
	});
});
