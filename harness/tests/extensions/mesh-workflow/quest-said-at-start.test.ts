/**
 * A session this machine's record puts on no quest as the mesh starts,
 * as one carried here or freshly spawned is until the quest workflow's
 * own start records it: its presence says its hypha once that is said
 * on the bus, its first turn's note names no session above it though
 * a hypha above carries an old mark, and no later note corrects it.
 */

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { ADVISORY } from "../../../extensions/mesh-workflow/delivery.ts";
import { SESSION_QUEST_CHANGED } from "../../../lib/internal/quest/sessions/session-quest.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { fixture, session, startSession } from "./support/mesh.ts";

const QUEST = "QEST-20261021-7M6JKG";

/** The fixture's hypha, under 5GV2AH, which still carries a mark. */
function orchestrated(): void {
	for (const [id, parent, mark] of [
		[QUEST, "QEST-20261021-5GV2AH", ""],
		["QEST-20261021-5GV2AH", "null", "orchestrator: true\n"],
	] as const) {
		mkdirSync(join(fixture.paths.quests, id), { recursive: true });
		writeFileSync(
			join(fixture.paths.quests, id, "README.md"),
			`---\nid: ${id}\nkind: quest\nparent: ${parent}\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\n${mark}---\n# ${id}\n`,
		);
	}
}

/** Where this machine records the fixture's session. */
const record = () => join(fixture.paths.sessions, `${session}.json`);

/** What the session's presence says of itself. */
const said = () =>
	createPresences(join(fixture.paths.mesh, "presence")).of(session);

/** The first turn's prompt section and whatever was said beside it. */
async function firstNote(
	fire: (name: string, payload?: unknown) => unknown,
): Promise<{ section: string | undefined; beside: unknown }> {
	const sections: Record<string, string> = {};
	const beside = await fire("before_agent_start", {
		systemPromptOptions: { sections },
	});
	return { section: sections["mesh-advisory"], beside };
}

describe("a session recorded on its quest after the mesh starts", () => {
	it("says its hypha once that is said on the bus, and names no session above it in its first turn's note", async () => {
		orchestrated();
		rmSync(record());
		const { fire, emit } = await startSession();
		writeFileSync(record(), JSON.stringify({ quest: QUEST }));
		expect(said()?.quest, "its peer read no hypha").toBeUndefined();

		emit(SESSION_QUEST_CHANGED, { quest: QUEST });

		expect(said()?.quest).toBe(QUEST);
		expect(Object.keys(said() ?? {})).not.toContain("orchestratedBy");
		const note = await firstNote(fire);
		expect(note.section).toBe(`[Mesh messages] ${ADVISORY}`);
		expect(note.beside, "and nothing corrects it").toBeUndefined();
	});
});
