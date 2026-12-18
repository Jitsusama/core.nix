/**
 * The drafts kept beside the learned rules: what a refused filing
 * leaves, so a lesson is not lost with the refusal.
 */
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	DRAFTS_MOST,
	openDraftStore,
} from "../../../lib/core/governance/drafts.ts";

let dir: string;
let path: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "gov-drafts-"));
	path = join(dir, "nested", "drafts.json");
});

afterEach(() => rmSync(dir, { recursive: true, force: true }));

const words = (listed: readonly { text: string }[]) =>
	listed.map((draft) => draft.text);

describe("the drafts kept beside the learned rules", () => {
	it("start empty where no file stands", () => {
		expect(openDraftStore(path).list()).toEqual([]);
	});

	it("keep a draft with an id, its time and why it was not filed", () => {
		const kept = openDraftStore(path).keep({
			text: "  Push before the gate.  ",
			why: "unanswered",
			session: "s1",
			hypha: "QEST-1",
		});

		expect(kept.id).toMatch(/^[0-9a-f]{8}$/);
		expect(kept.text).toBe("Push before the gate.");
		expect(kept.keptAt).toMatch(/^\d{4}-\d{2}-\d{2}T/);
		expect(openDraftStore(path).list()).toEqual([kept]);
	});

	it("keep the same words once, as they were kept last", () => {
		const store = openDraftStore(path);
		store.keep({ text: "One.", why: "unanswered" });
		store.keep({ text: "Two.", why: "unanswered" });
		const again = store.keep({ text: "One.", why: "strict" });

		expect(words(store.list())).toEqual(["Two.", "One."]);
		expect(store.list().at(-1)).toEqual(again);
	});

	it("keep what the person answered with the time of their line", () => {
		const kept = openDraftStore(path).keep({
			text: "One.",
			why: "fed",
			answered: "2026-12-18T20:00:00.000Z",
		});

		expect(kept.answered).toBe("2026-12-18T20:00:00.000Z");
	});

	it("drop the drafts with the words filed, and no other", () => {
		const store = openDraftStore(path);
		store.keep({ text: "One.", why: "unanswered" });
		store.keep({ text: "Two.", why: "unanswered" });

		store.drop(["One."]);

		expect(words(store.list())).toEqual(["Two."]);
	});

	it("keep the newest and let the oldest go past the most it holds", () => {
		const store = openDraftStore(path);
		for (let n = 0; n <= DRAFTS_MOST; n += 1) {
			store.keep({ text: `Rule ${n}.`, why: "unanswered" });
		}

		const kept = words(store.list());
		expect(kept).toHaveLength(DRAFTS_MOST);
		expect(kept[0]).toBe("Rule 1.");
		expect(kept.at(-1)).toBe(`Rule ${DRAFTS_MOST}.`);
	});

	it("read a file that is no list, or an entry that is no draft, as nothing", () => {
		const store = openDraftStore(path);
		store.keep({ text: "One.", why: "unanswered" });
		const whole = JSON.parse(readFileSync(path, "utf8")) as unknown[];
		writeFileSync(path, JSON.stringify([...whole, { text: 4 }, "words"]));

		expect(words(store.list())).toEqual(["One."]);

		writeFileSync(path, "{not json");
		expect(store.list()).toEqual([]);
	});
});
