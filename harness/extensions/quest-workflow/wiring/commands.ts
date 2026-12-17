/**
 * The workflow's slash commands, for a person at the prompt: `/hypha`
 * to see the hypha this session extends or list them, and
 * `/hypha-regrow` to carry on one of its sessions. Each still runs by
 * the name it had, `/quest` and `/quest-resume`, which says where it
 * went.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { saidId, saidPriority } from "../../../lib/core/quest/said.ts";
import { listAllQuests } from "../lifecycle.ts";
import { formatQuestList } from "../render.ts";
import { resumeQuestSession } from "../resume.ts";
import type { QuestState } from "../state.ts";

/** Register `/hypha` and `/hypha-regrow`, and the names they had. */
export function registerQuestCommands(
	pi: ExtensionAPI,
	state: QuestState,
): void {
	const shown: Parameters<ExtensionAPI["registerCommand"]>[1] = {
		description:
			"Show the hypha this session extends, or `/hypha list` for every hypha of the mycelium here.",
		handler: async (args, ctx) => {
			if (args?.trim() === "list") {
				const entries = listAllQuests(state);
				ctx.ui.notify(
					entries.length > 0
						? formatQuestList(entries)
						: `No hyphae under ${state.questsRoot}.`,
					"info",
				);
				return;
			}
			const tag = saidId(state.questId ?? "");
			ctx.ui.notify(
				state.questId
					? `Hypha ${tag} (${state.questStatus}, ${saidPriority(state.questPriority ?? "active")}) → ${state.questDir}`
					: "This session extends no hypha.",
				"info",
			);
		},
	};
	const regrown: Parameters<ExtensionAPI["registerCommand"]>[1] = {
		description:
			"Carry on a session of the hypha this one extends: switch pi to it, or in a host, have the host adopt it. Usage: `/hypha-regrow <session-id>`",
		handler: (args, ctx) => resumeQuestSession(pi, state, args, ctx),
	};
	pi.registerCommand("hypha", shown);
	pi.registerCommand("hypha-regrow", regrown);
	// The names they had, for a hand that still types them.
	pi.registerCommand("quest", {
		...shown,
		description: "Once the name of `/hypha`, which it runs.",
	});
	pi.registerCommand("quest-resume", {
		...regrown,
		description: "Once the name of `/hypha-regrow`, which it runs.",
	});
}
