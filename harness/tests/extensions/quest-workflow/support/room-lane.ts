/**
 * What the tests of a pi a spawn starts on a cloud room share: the room
 * and the hypha they name, a lane asked of that room, and stand-ins for
 * the room's node, the share, the making of a lane's folder and a
 * start's name.
 */
import {
	type MakeRoomFolder,
	type ShareQuest,
	type StartOnNode,
	startNames,
} from "../../../../extensions/quest-workflow/verbs/spawn-held.ts";
import type {
	DeclaredFence,
	FenceDeclaration,
	FenceKind,
} from "../../../../lib/internal/fence/fence-declaration.ts";
import type { NodeStart } from "../../../../lib/mesh/node.ts";
import type { Need } from "../../../../lib/mesh/placement.ts";
import { fakeDriver } from "../../../lib/terminal/fakes.ts";

/** The room every case starts on, named as a provider names one. */
export const ROOM = "skiff-cloud-room-pur3w9-1796385722";

/** The hypha every case's lane is for. */
export const QUEST = "QEST-20261025-85PKB2";

/** A start's name, a session's kind of id, named at 16:21:29 UTC on 4 December. */
export const ONCE = "01a241dc-57a3-7f60-8a1b-2c3d4e5ff6da";

const opening = {
	platform: "linux",
	ancestry: false,
	settings: { drivers: { kitty: { path: "/bin/sh" } } },
	env: { KITTY_PANE: "1" },
} as const;

/** A lane asked of the room from a folder that is no repository's. */
export function lane(
	more: {
		sandbox?: DeclaredFence;
		fence?: FenceDeclaration;
		command?: string;
		cwd?: string;
		machine?: string;
		needs?: readonly Need[];
		firstText?: string;
		dryRun?: boolean;
	} = {},
) {
	return {
		machine: more.machine ?? ROOM,
		needs: more.needs ?? [{ kind: "cloud" } as const],
		...(more.sandbox ? { sandbox: more.sandbox } : {}),
		...(more.fence ? { fence: more.fence } : {}),
		command: more.command ?? "pi",
		cwd: more.cwd ?? "/home/joel/.local/share/pi/quests/QEST-20261025-85PKB2",
		home: "/home/joel",
		questId: QUEST,
		layout: "tab",
		...(more.firstText !== undefined ? { firstText: more.firstText } : {}),
		options: {
			...opening,
			drivers: [fakeDriver("kitty")],
			dryRun: more.dryRun ?? false,
		},
	} as const;
}

/**
 * A room's node that starts whatever it is asked, keeping each ask, and
 * says the hold began in `began`, or says no fence where that is none.
 */
export function room(began?: FenceKind) {
	const asked: NodeStart[] = [];
	const start: StartOnNode = async (one) => {
		asked.push(one);
		return {
			ok: true,
			started: {
				machine: one.machine,
				held: "183beccf",
				folder: one.folder ?? "/home/worker",
				attach: ["mycelium", "attach", "183beccf"],
				...(began ? { fence: began } : {}),
			},
		};
	};
	return { asked, start };
}

/**
 * Sharing that answers `answer`, keeping each quest it shared and whether
 * it was given as a seat's own.
 */
export function sharing(
	answer: Awaited<ReturnType<ShareQuest>> = { ok: true },
) {
	const shared: string[] = [];
	const seated: (boolean | undefined)[] = [];
	const share: ShareQuest = async (questId, _machine, seat) => {
		shared.push(questId);
		seated.push(seat);
		return answer;
	};
	return { shared, seated, share };
}

/** Folder-making that answers `answer`, keeping what it was asked to make. */
export function making(
	answer: Awaited<ReturnType<MakeRoomFolder>> = { ok: true },
) {
	const made: [string, string][] = [];
	const make: MakeRoomFolder = async (machine, folder) => {
		made.push([machine, folder]);
		return answer;
	};
	return { made, make };
}

/** Names that give every start `ONCE`, as a first ask is named. */
export const named = () => ({
	...startNames(),
	nameFor: () => ONCE,
});
