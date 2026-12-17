/**
 * Table-of-contents renderer: produce the at-a-glance index
 * of the whole tree on demand. This builds the markdown; it
 * does not write a file. Nothing auto-generates a QUESTS.md,
 * so a consumer that wants one calls this and writes the
 * result itself.
 *
 * Shape:
 *
 *     # Quests
 *
 *     ## 🚀 Driving
 *
 *     - ◆ ○ `QEST-...` Title One
 *     - ◇ ◐ `QEST-...` Title Two
 *
 *     ## ⚡ Active
 *
 *     ...
 *
 * Quests are grouped by priority (Driving, Active, Queued,
 * Bench, Someday) and within each group sorted by rank.
 * Concluded and retired quests collapse into a single
 * trailing section so they don't crowd the live work. So do
 * the quests a worker machine left behind (`left-behind.ts`),
 * under a heading of their own below Queued, each with the
 * machine it was found on and the day it was last written,
 * whatever priority its README still says.
 */

import type { QuestPriority } from "../../../quest/types.ts";
import type { QuestEntry, QuestIndex } from "./discovery.ts";
import { type LeftBehind, leftBehind, type TakenUp } from "./left-behind.ts";
import { QUEST_KIND_MARK, QUEST_STATUS_MARK } from "./quest-marks.ts";

const PRIORITY_LABELS: Array<{ priority: QuestPriority; label: string }> = [
	{ priority: "driving", label: "🚀 Driving" },
	{ priority: "active", label: "⚡ Active" },
	{ priority: "queued", label: "📋 Queued" },
	{ priority: "bench", label: "🪑 Bench" },
	{ priority: "someday", label: "🌌 Someday" },
];

function questLine(entry: QuestEntry): string {
	const fm = entry.doc.frontMatter;
	const kindGlyph = QUEST_KIND_MARK[fm.kind] ?? "·";
	const statusGlyph = QUEST_STATUS_MARK[fm.status] ?? "·";
	const title = entry.doc.title ?? "(untitled)";
	return `- ${kindGlyph} ${statusGlyph} \`${fm.id}\` ${title}`;
}

/** The priority the left-behind quests are drawn below. */
const LEFT_BELOW: QuestPriority = "queued";

/** A left-behind quest's line: its own, then where it was found and when it last moved. */
function leftLine(entry: QuestEntry, left: LeftBehind): string {
	const moved = left.written
		? `last written ${left.written.slice(0, 10)}`
		: `taken up ${left.takenUp.slice(0, 10)}`;
	return `${questLine(entry)} (found on ${left.on}, ${moved})`;
}

function sortEntries(entries: QuestEntry[]): QuestEntry[] {
	return [...entries].sort((a, b) => {
		const rankCmp = a.doc.frontMatter.rank - b.doc.frontMatter.rank;
		if (rankCmp !== 0) return rankCmp;
		return a.doc.frontMatter.id.localeCompare(b.doc.frontMatter.id);
	});
}

/**
 * Render the TOC as a markdown string, given what the node says of the
 * quests it took up from worker machines, where it says.
 */
export function renderToc(index: QuestIndex, taken?: TakenUp): string {
	const live: QuestEntry[] = [];
	const concluded: QuestEntry[] = [];
	const left = new Map<QuestEntry, LeftBehind>();
	for (const entry of index.quests.values()) {
		const status = entry.doc.frontMatter.status;
		const behind = leftBehind(taken, entry.doc.frontMatter.id);
		if (status === "concluded" || status === "retired") {
			concluded.push(entry);
		} else if (behind) {
			left.set(entry, behind);
		} else {
			live.push(entry);
		}
	}

	const sections: string[] = ["# Hyphae", ""];
	for (const { priority, label } of PRIORITY_LABELS) {
		const group = sortEntries(
			live.filter((e) => e.doc.frontMatter.priority === priority),
		);
		if (group.length > 0) {
			sections.push(`## ${label}`, "");
			for (const entry of group) sections.push(questLine(entry));
			sections.push("");
		}
		if (priority !== LEFT_BELOW || left.size === 0) continue;
		sections.push("## 🧳 Left Behind", "");
		for (const entry of sortEntries([...left.keys()])) {
			const behind = left.get(entry);
			if (behind) sections.push(leftLine(entry, behind));
		}
		sections.push("");
	}

	if (concluded.length > 0) {
		sections.push("## 🗄️ Autolysed and Regressed", "");
		for (const entry of sortEntries(concluded)) sections.push(questLine(entry));
		sections.push("");
	}

	return `${sections.join("\n").replace(/\n+$/, "")}\n`;
}
