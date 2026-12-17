/**
 * The config query verb.
 *
 * Reports where quest-workflow reads its configuration and the
 * effective values, marking each as set in the file or fallen
 * back to a built-in default, so the user can see and trust what
 * the harness is doing without guessing paths. Given a `ref`, it sets a
 * quest's own setting instead: how its sessions hear the mesh, the
 * subjects they say they work on, whether it is the person's steward,
 * or the quest whose Context it works to; given only an `id`, it says
 * all four.
 */

import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { hosted, sessionEnv } from "../../../lib/core/session/index.ts";
import {
	type ConfigLoadResult,
	getSection,
	loadPackageConfig,
} from "../../../lib/internal/config/loader.ts";
import {
	type MachineHidden,
	machineHidden,
} from "../../../lib/internal/fence/fence-hidden.ts";
import {
	foundSaid,
	rowsFound,
} from "../../../lib/internal/fence/fence-hidden-rows.ts";
import { askedSandbox } from "../../../lib/internal/fence/fence-stage.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { dataDir, packageConfigPath } from "../../../lib/internal/paths.ts";
import { heavySaid } from "../../../lib/internal/priority/heavy-said.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { parseQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import { stewards } from "../../../lib/internal/quest/fields/orchestration.ts";
import {
	WORKS_TO,
	worksTo,
} from "../../../lib/internal/quest/fields/works-to.ts";
import {
	isQuest,
	readmeFor,
} from "../../../lib/internal/quest/workspace/above.ts";
import { roomBefore } from "../../../lib/internal/room/layout.ts";
import { roomWorkFolder } from "../../../lib/internal/room/place.ts";
import { HOST_TOKEN_BEFORE } from "../../../lib/internal/sandbox/host-token-told-before.ts";
import { SANDBOX_NAMES } from "../../../lib/internal/sandbox/sandbox.ts";
import {
	settledChangeHost,
	whyNoChangeHost,
} from "../../../lib/internal/workplace/change-host.ts";
import {
	HOST_TOKEN_FOLDER,
	type HostTokenTold,
	settledHostToken,
	whyNoHostToken,
} from "../../../lib/internal/workplace/change-host-token.ts";
import { settledHeavy } from "../../../lib/internal/workplace/heavy.ts";
import {
	ownConfig,
	STRAYED,
	strayed,
} from "../../../lib/internal/workplace/own-config.ts";
import {
	type RoomTold,
	settledRoom,
	whyNoRoom,
} from "../../../lib/internal/workplace/room.ts";
import {
	commandNamed,
	settledTokenCommand,
	whyNoTokenCommand,
} from "../../../lib/internal/workplace/token-command.ts";
import {
	isOwnMachine,
	type SettledWorkplace,
	settledWorkplace,
	whyUntimed,
	whyUntold,
} from "../../../lib/internal/workplace/workplace.ts";
import { questAddress } from "../../../lib/mesh/address.ts";
import {
	hubTakesNone,
	LONGEST_WORD,
	overLongWords,
	routingWords,
} from "../../../lib/mesh/need-route.ts";
import {
	declaredSubjects,
	LONGEST_SUBJECT,
	MOST_SUBJECTS,
	ownedPrefixes,
	ownerLinesAt,
	ownersFile,
	subjectsOf,
} from "../../../lib/mesh/subjects.ts";
import type { QuestFrontMatter } from "../../../lib/quest/types.ts";
import {
	parseQuestWorkflowConfig,
	QUEST_WORKFLOW_SLUG,
	type QuestWorkflowConfig,
	summarizeQuestConfig,
} from "../config.ts";
import type { QuestState } from "../state.ts";
import { defaultWorkspaceRoot } from "../workspace.ts";
import { addressOf } from "./address.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";

/** How the report says a quest's hearing is set, and the refusal too. */
const HEARS_USAGE =
	"config with id and ref hears=addressed or hears=all sets how a hypha's sessions hear the mesh: addressed hears in full only what is put to them, all as every peer does.";

/** How the report says a quest's subjects are set, and the refusal too. */
const SUBJECTS_USAGE = `config with id and ref subjects=a,b sets the subjects a hypha's sessions say they work on, after the owner prefixes the machine's config names its address for, ${MOST_SUBJECTS} places in all, so a need on the mesh finds them by those; subjects= clears them.`;

/** The ref that sets a quest's subjects, before its list. */
const SUBJECTS_REF = "subjects=";

/** How the report says a quest is made the person's steward. */
const STEWARD_USAGE =
	"config with id and ref steward=true makes a hypha the person's steward, whose session carries what needs the person from every hypha below it, up to the next steward, and nothing else; steward=false clears it.";

/** The ref that says whether a quest is the person's steward. */
const STEWARD_REF = "steward=";

/** The ref that names the quest whose Context a quest works to. */
const WORKS_TO_REF = `${WORKS_TO}=`;

/** How the report says a quest names the Context it works to. */
const WORKS_TO_USAGE = `config with id and ref ${WORKS_TO_REF}QEST-… names the hypha whose Context section a hypha's sessions read in their prompt, any hypha at all, which is told nothing and orders nothing by it; ${WORKS_TO_REF} clears it.`;

/** Every setting a quest's own `ref` can name, for a refusal or report. */
const USAGE = `${HEARS_USAGE} ${SUBJECTS_USAGE} ${STEWARD_USAGE} ${WORKS_TO_USAGE}`;

/** How a quest's hearing reads, said as its sessions doing it. */
const ONLY_PUT = "only what is put to them, glancing at the rest";
const AS_EVERY_PEER = "as every peer does";

/**
 * Report the config, or with a `ref` set a quest's own setting: how
 * its sessions hear the mesh, or the subjects they say they work on,
 * both of which an `id` alone reports.
 */
export async function config(
	state: QuestState,
	params: QuestToolParams,
): Promise<QuestResult> {
	if (params.ref?.trim().startsWith(SUBJECTS_REF)) {
		return setSubjects(state, params);
	}
	if (params.ref?.trim().startsWith(STEWARD_REF)) {
		return setSteward(state, params);
	}
	if (params.ref?.trim().startsWith(WORKS_TO_REF)) {
		return setWorksTo(state, params);
	}
	if (params.ref?.trim()) return setHearing(state, params);
	if (params.id?.trim()) return hearingOf(state, params);
	return configReport();
}

/** The quest `id` names, or a refusal saying why it names none. */
function questNamed(
	state: QuestState,
	params: QuestToolParams,
): { questId: string; questDir: string } | { refusal: string } {
	const target = addressOf(state, params.id, { focused: false });
	if ("refusal" in target) return target;
	if (target.documentId) {
		return {
			refusal: `${target.documentId} is a document; a hypha hears the mesh. Name its hypha, ${target.questId}, instead.`,
		};
	}
	return target;
}

/**
 * How the quest `id` names hears the mesh, naming a way written by hand
 * that can't be read, which leaves it hearing as every peer does.
 */
function hearingOf(state: QuestState, params: QuestToolParams): QuestResult {
	const target = questNamed(state, params);
	if ("refusal" in target) return refuse(target.refusal);
	let fm: QuestFrontMatter | undefined;
	try {
		fm = parseQuestFrontMatter(
			readFileSync(join(target.questDir, "README.md"), "utf8"),
		)?.frontMatter;
	} catch {
		// An unreadable README reads as no front matter, refused below.
	}
	if (!fm) {
		return refuse(`${target.questId}'s README has no readable front matter.`);
	}
	const declare = `${subjectsSaid(target.questId, fm)}${stewardSaid(fm)}${worksToSaid(fm)}`;
	const stray = fm._extra?.hears;
	if (stray !== undefined) {
		const said = JSON.stringify(stray);
		return ok(
			`${target.questId}'s front matter says hears: ${said}, but ${said} isn't a way of hearing, so its sessions hear ${AS_EVERY_PEER}. ${declare} ${USAGE}`,
		);
	}
	const how = fm.hears === "addressed" ? ONLY_PUT : AS_EVERY_PEER;
	return ok(`${target.questId}'s sessions hear ${how}. ${declare} ${USAGE}`);
}

/**
 * The owner prefixes the machine's config names the quest's address
 * for, which its signing session says first; a session's own address
 * may own more, which only it knows. Read through the session's own
 * environment, as presence reads it, so under a host the two agree.
 */
function ownedByQuest(questId: string): string[] {
	const env = hosted() ? sessionEnv().snapshot() : process.env;
	return ownedPrefixes(ownerLinesAt(ownersFile(env)), [questAddress(questId)]);
}

/**
 * What the quest's sessions say they work on, as presence publishes
 * it: what they own, then what the README declares, naming any of
 * those the node would pass over or the places would leave out, and
 * which it declares name no work a need is routed by or say a word
 * whose hub no need reaches. What it owns is the machine's config,
 * which `subjects=` can't change, so it is said apart, as the owners
 * file's to mend.
 */
function subjectsSaid(questId: string, fm: QuestFrontMatter): string {
	const owned = subjectsOf(ownedByQuest(questId), []);
	const declared = declaredSubjects(fm._extra?.subjects);
	const said = subjectsOf(owned, declared);
	const left = declared.filter((one) => !said.includes(one));
	const silent = said.filter(
		(one) => declared.includes(one) && namesNoWork(one),
	);
	// Set by hand or before config refused them, so said here, where
	// their hubs would otherwise go quiet unseen (#2220's fifth council,
	// F3, F7, F9 and F11).
	const hubless = said.filter(
		(one) => declared.includes(one) && !namesNoWork(one) && hubTakesNone(one),
	);
	const parts = [
		said.length > 0
			? `They say they work on ${said.join(", ")}`
			: "They say they work on nothing",
	];
	if (silent.length > 0) {
		parts.push(
			`of which ${silent.join(", ")} ${silent.length === 1 ? "names" : "name"} no work a need is routed by`,
		);
	}
	if (hubless.length > 0) {
		parts.push(
			`of which ${hubless.join(", ")} ${hubless.length === 1 ? "says a word" : "say words"} past ${LONGEST_WORD} characters, which no need keeps, so ${hubless.length === 1 ? "its hub takes" : "their hubs take"} none`,
		);
	}
	if (owned.length > 0) parts.push(`owning ${owned.join(", ")}`);
	// No refusal guards the owners file, so an owned prefix no need can
	// reach would otherwise go quiet unseen (#2220's round 8, F10).
	const ownedHubless = owned.filter(hubTakesNone);
	if (ownedHubless.length > 0) {
		parts.push(
			`of which ${ownedHubless.join(", ")} ${ownedHubless.length === 1 ? "takes" : "take"} no need, which the machine's owners file must mend`,
		);
	}
	if (left.length > 0) {
		parts.push(`leaving out ${left.length} its README declares`);
	}
	return `${parts.join(", ")}.`;
}

/**
 * Whether a subject names no work a need is routed by: its narrowest
 * part, after its last colon, dot or slash with a `.service` ending
 * set aside, holds no word routing reads, as x:can or hooks:after, so
 * no need ever finds a cell by it.
 */
function namesNoWork(subject: string): boolean {
	return routingWords(subject).length === 0;
}

/**
 * A subject's word as the subject writes it, where words are read
 * lowercased, so a refusal names what its writer can find. Its last
 * place is taken, since a subject's words come from its narrowest part;
 * the word as read stands where lowercasing changes the subject's
 * length, so no place in one maps to the other (#2220's sixth
 * council, F59).
 */
function asWritten(word: string, subject: string): string {
	const lower = subject.toLowerCase();
	const at = lower.lastIndexOf(word);
	return at < 0 || lower.length !== subject.length
		? word
		: subject.slice(at, at + word.length);
}

/**
 * Set the subjects the quest `id` names (else the loaded one) says its
 * sessions work on, on its front matter, so every session on it declares
 * the same; an empty list clears them. Refused, changing nothing, when
 * the node would read fewer than were said, or when one names no work a
 * need is routed by.
 */
function setSubjects(state: QuestState, params: QuestToolParams): QuestResult {
	const target = questNamed(state, params);
	if ("refusal" in target) return refuse(target.refusal);
	const listed = (params.ref ?? "").trim().slice(SUBJECTS_REF.length);
	const said = [...new Set(declaredSubjects(listed.split(",")))];
	const subjects = subjectsOf([], said);
	if (subjects.length < said.length) {
		const dropped = said.filter((one) => !subjects.includes(one));
		return refuse(
			`Nothing changed: mycelium's node reads at most ${MOST_SUBJECTS} subjects, each plain text of at most ${LONGEST_SUBJECT} characters, and would pass over ${dropped.length} of these. ${SUBJECTS_USAGE}`,
		);
	}
	// Refused by the one rule led areas and the report read, so the three
	// can't part, and worded by its causes (#2220's sixth council, F45
	// and F47). The rule is just these two causes, so every subject it
	// refuses is named by one, and both are said at once, so a writer
	// mending one isn't refused again for the other (seventh council,
	// F62, F65, F70 and F71).
	const hubless = subjects.filter(hubTakesNone);
	const silent = hubless.filter(namesNoWork);
	const overLong = hubless.flatMap((one) =>
		overLongWords(one).map((word) => `${asWritten(word, one)} in ${one}`),
	);
	const causes = [
		...(silent.length > 0
			? [
					`a need finds a cell by the words of a subject's narrowest part, after its last colon, dot or slash with a .service ending set aside, and ${silent.join(", ")} ${silent.length === 1 ? "holds" : "hold"} none there, each word too short, too long or as common as can or after`,
				]
			: []),
		...(overLong.length > 0
			? [
					`a subject's hub takes a need only when it says every word of the subject's narrowest part, and no need keeps a word past ${LONGEST_WORD} characters, so its hub would take none for ${overLong.join(", ")}`,
				]
			: []),
	];
	if (causes.length > 0) {
		return refuse(
			`Nothing changed: ${causes.join(". Besides, ")}. Name the work itself there, in words of at most ${LONGEST_WORD} characters. ${SUBJECTS_USAGE}`,
		);
	}
	const owned = subjectsOf(ownedByQuest(target.questId), []);
	const published = subjectsOf(owned, subjects);
	const crowded = subjects.filter((one) => !published.includes(one));
	if (crowded.length > 0) {
		return refuse(
			`Nothing changed: the machine's config names ${target.questId} the owner of ${owned.join(", ")}, which take ${owned.length} of the ${MOST_SUBJECTS} places first, so ${crowded.length} of these would never be said. ${SUBJECTS_USAGE}`,
		);
	}
	let changed = false;
	const outcome = mutateQuestFrontMatter(target.questDir, (fm) => {
		const before = JSON.stringify(fm._extra?.subjects ?? []);
		if (before === JSON.stringify(subjects)) return undefined;
		changed = true;
		const { subjects: _dropped, ...others } = fm._extra ?? {};
		const extra = subjects.length > 0 ? { ...others, subjects } : others;
		const { _extra: _old, ...rest } = fm;
		return Object.keys(extra).length > 0 ? { ...rest, _extra: extra } : rest;
	});
	if (!outcome.ok) return refuse(outcome.guidance);
	const what =
		subjects.length > 0
			? `say they work on ${subjects.join(", ")}`
			: "declare no subjects of their own";
	if (!changed) return ok(`${target.questId}'s sessions already ${what}.`);
	appendJourneyByPath(target.questDir, `Its sessions now ${what}.`);
	return ok(
		`${target.questId}'s sessions now ${what}, from their next refresh, so a need on the mesh about those finds them.`,
	);
}

/**
 * Set how the quest `id` names (else the loaded one) hears the mesh, on
 * its front matter, so it holds through restarts and respawns and
 * every session on it hears the same.
 */
function setHearing(state: QuestState, params: QuestToolParams): QuestResult {
	const said = /^hears=(addressed|all)$/.exec(params.ref?.trim() ?? "")?.at(1);
	if (said !== "addressed" && said !== "all") {
		return refuse(`Nothing changed: ${USAGE}`);
	}
	const target = questNamed(state, params);
	if ("refusal" in target) return refuse(target.refusal);
	let changed = false;
	const outcome = mutateQuestFrontMatter(target.questDir, (fm) => {
		const next = said === "addressed" ? "addressed" : undefined;
		const stray = fm._extra?.hears !== undefined;
		if (fm.hears === next && !stray) return undefined;
		changed = true;
		const plain = hearsEverything(fm);
		return next ? { ...plain, hears: next } : plain;
	});
	if (!outcome.ok) return refuse(outcome.guidance);
	const how = said === "addressed" ? ONLY_PUT : AS_EVERY_PEER;
	if (!changed) {
		return ok(`${target.questId}'s sessions already hear ${how}.`);
	}
	appendJourneyByPath(
		target.questDir,
		`Its sessions now hear the mesh ${how}.`,
	);
	return ok(
		`${target.questId}'s sessions now hear ${how}, from their next delivery.`,
	);
}

/**
 * Make the quest `id` names (else the loaded one) the person's steward,
 * or no longer, on its front matter, so every session below it finds
 * the same steward by walking up its parents.
 */
function setSteward(state: QuestState, params: QuestToolParams): QuestResult {
	const said = /^steward=(true|false)$/.exec(params.ref?.trim() ?? "")?.at(1);
	if (said === undefined) return refuse(`Nothing changed: ${USAGE}`);
	const target = questNamed(state, params);
	if ("refusal" in target) return refuse(target.refusal);
	const next = said === "true";
	let changed = false;
	const outcome = mutateQuestFrontMatter(target.questDir, (fm) => {
		const stray = fm._extra?.steward !== undefined;
		if (fm.steward === (next || undefined) && !stray) return undefined;
		changed = true;
		const plain = withoutSteward(fm);
		return next ? { ...plain, steward: true } : plain;
	});
	if (!outcome.ok) return refuse(outcome.guidance);
	const what = next
		? "is the person's steward, carrying what needs the person from every hypha below it"
		: "is not the person's steward";
	if (!changed) return ok(`${target.questId} already ${what}.`);
	appendJourneyByPath(target.questDir, `It now ${what}.`);
	return ok(
		`${target.questId} now ${what}, from each session's next refresh of its hypha.`,
	);
}

/**
 * Name the quest whose Context the quest `id` names (else the loaded
 * one) works to, or none, on its front matter: its sessions read that
 * section in their prompt from their next turn. One this machine holds
 * no README of is refused, since nothing would be read of it, as is
 * the quest itself, whose own Context stands by `context-stands`.
 */
function setWorksTo(state: QuestState, params: QuestToolParams): QuestResult {
	const said = (params.ref?.trim() ?? "").slice(WORKS_TO_REF.length).trim();
	if (said !== "" && !isQuest(said)) {
		return refuse(
			`Nothing changed: ${JSON.stringify(said)} is no hypha's id. ${WORKS_TO_USAGE}`,
		);
	}
	const target = questNamed(state, params);
	if ("refusal" in target) return refuse(target.refusal);
	if (said === target.questId) {
		return refuse(
			`Nothing changed: ${said} is the hypha itself. Its own Context stands in its sessions' prompts where its README says context-stands: true.`,
		);
	}
	// Read where its sessions' prompts read it: the quests root, or the
	// copy a carry brought for this quest.
	const held = readmeFor(state.questsRoot, said, {
		workspaces: defaultWorkspaceRoot(),
		quest: target.questId,
	});
	if (said !== "" && !existsSync(held.path)) {
		return refuse(
			`Nothing changed: this machine holds no README of ${said}, so nothing of its Context would be read here.`,
		);
	}
	let changed = false;
	const outcome = mutateQuestFrontMatter(target.questDir, (fm) => {
		const stray = fm._extra?.[WORKS_TO];
		if ((said === "" ? undefined : said) === stray) return undefined;
		changed = true;
		const { [WORKS_TO]: _dropped, ...others } = fm._extra ?? {};
		return {
			...fm,
			_extra: said === "" ? others : { ...others, [WORKS_TO]: said },
		};
	});
	if (!outcome.ok) return refuse(outcome.guidance);
	const what =
		said === ""
			? "names no hypha whose Context it works to"
			: `works to ${said}'s Context`;
	if (!changed) return ok(`${target.questId} already ${what}.`);
	appendJourneyByPath(target.questDir, `It now ${what}.`);
	return ok(
		`${target.questId} now ${what}, from each session's next turn on it${said === "" ? "" : `: that section stands in their prompts, and ${said} is told nothing of it`}.`,
	);
}

/**
 * The quest whose Context a quest works to, said after its steward,
 * naming one written by hand that names no quest, which is read as
 * none.
 */
function worksToSaid(fm: QuestFrontMatter): string {
	const named = worksTo(fm);
	if (named !== undefined) return ` It works to ${named}'s Context.`;
	const stray = fm._extra?.[WORKS_TO];
	if (stray === undefined) return "";
	return ` Its front matter says ${WORKS_TO}: ${JSON.stringify(stray)}, which names no other hypha, so it works to no hypha's Context.`;
}

/**
 * Whether a quest is the person's steward, said after its subjects,
 * naming a steward written by hand that can't be read, which makes it
 * none.
 */
function stewardSaid(fm: QuestFrontMatter): string {
	if (stewards(fm)) return " It is the person's steward.";
	const stray = fm._extra?.steward;
	if (stray === undefined) return "";
	const said = JSON.stringify(stray);
	return ` Its front matter says steward: ${said}, but only true makes a steward, so it is not the person's steward.`;
}

/**
 * A quest's front matter without the steward setting, one written by
 * hand that the parser left in `_extra` included.
 */
function withoutSteward(fm: QuestFrontMatter): QuestFrontMatter {
	const { steward: _dropped, _extra, ...rest } = fm;
	if (!_extra) return rest;
	const { steward: _stray, ...others } = _extra;
	return Object.keys(others).length > 0 ? { ...rest, _extra: others } : rest;
}

/**
 * A quest's front matter without the hearing setting, a way written by
 * hand it couldn't read included.
 */
function hearsEverything(fm: QuestFrontMatter): QuestFrontMatter {
	const { hears: _dropped, _extra, ...rest } = fm;
	if (!_extra) return rest;
	const { hears: _stray, ...others } = _extra;
	return Object.keys(others).length > 0 ? { ...rest, _extra: others } : rest;
}

/**
 * The place a spawn's lines name and the guards on work there decide
 * by, so the person who set it can see it took without provoking a
 * refusal: the machine the config names beside the name this machine
 * goes by, since a name that isn't this machine's refuses nothing
 * here, or why the config names none. A name that is this machine's
 * but for its case is said so: the guards take it, but a spawn hands
 * the name on as written, and a machine is named exactly.
 */
function ownMachineSaid(place: SettledWorkplace): string {
	const own = place.ownMachine;
	if (own === undefined) {
		return `The person's own machine: not told, since ${whyUntold(place)}`;
	}
	const here = thisMachine();
	if (own === here) {
		return `The person's own machine: ${own}, which this machine is`;
	}
	return isOwnMachine(here, own)
		? `The person's own machine: ${own}, which this machine, ${here}, is but for its case: write it as ${here}, since a spawn names a machine exactly`
		: `The person's own machine: ${own}, which this machine, ${here}, isn't`;
}

/**
 * The projects whose runs the queue times, as the config tells them,
 * so the person who set them can see they took. A config that tried
 * to tell some and can't be read says so here, in the reader's fixed
 * words, rather than pass for one that never named any.
 */
function timedProjectsSaid(place: SettledWorkplace): string {
	const timed = place.timedProjects ?? [];
	if (timed.length > 0) {
		return `Projects whose runs are timed: ${timed.join(", ")}`;
	}
	const why = whyUntimed(place);
	return why === undefined
		? "Projects whose runs are timed: none told"
		: `Projects whose runs are timed: none read, since ${why}`;
}

/**
 * The places this machine hides of its own from every fenced command,
 * as the fence itself reads them now: how many, the file they were
 * read from, which is the home folder's own config whatever config
 * home this pi was started with, and which of them name a place that
 * holds nothing, so the person who named them can see they took, and
 * that each found its place, without a fence laid to probe them. Where
 * the fence doesn't take them it is the fence's own refusal, which
 * says what mends it, and which may have read every row: a place the
 * disk contradicts is refused after the rows are read.
 *
 * Which rows hold something is said to a session outside the fence
 * alone, by `fenced`. A fenced session's commands see each hidden
 * folder laid empty, and the fence keeps from them whether one holds
 * anything; and a pi started inside a fence would read every folder
 * row's place as holding nothing.
 */
function hiddenSaid(
	machine: MachineHidden,
	home: string,
	fenced: boolean,
): string {
	if ("refused" in machine) {
		return `Places this machine hides of its own: not taken, since ${machine.refused}`;
	}
	const rows = machine.places.length;
	if (rows === 0) {
		return `Places this machine hides of its own: none told in ${machine.from}`;
	}
	const found = fenced
		? "; which of them hold anything is said to a session outside the fence alone"
		: foundSaid(rows, rowsFound(machine.places, home));
	return `Places this machine hides of its own: ${rows}, read from ${machine.from}${found}`;
}

/**
 * The host this machine's changes live on, how that host's token is
 * asked for and handed to a fenced command, the command its
 * launcher resolves a gateway key by and where a cloud machine keeps
 * what its sessions share, as the config tells them, so the
 * person who set them can see they took. One told nothing says what
 * the machine then does without; a config that tried to tell one and
 * can't be read says so, in the reader's fixed words, rather than pass
 * for one that never named any. Each is read from the home folder's
 * own config (`own`), as the fence and a host read them, whatever
 * config home pi was started with, so the lines say what those two go
 * by; a host told a command as it starts keeps it until it restarts,
 * and one told none reads it at its next request. A command is said
 * by its program and how many words follow, never the words.
 */
function launcherFactsSaid(own: ConfigLoadResult): string[] {
	const host = settledChangeHost(own);
	const token = settledHostToken(own);
	const command = settledTokenCommand(own);
	const room = settledRoom(own);
	const why = (unread: string | false | undefined) =>
		strayed(own) ? STRAYED : unread || undefined;
	const whyNoToken = why(token.unread && whyNoHostToken(token.unread));
	const said = (
		label: string,
		told: string | undefined,
		without: string,
		why: string | undefined,
	) => {
		if (told !== undefined) return `${label}: ${told}`;
		return why === undefined
			? `${label}: none told, so ${without}`
			: `${label}: none read, since ${why}, so ${without}`;
	};
	return [
		said(
			"The change host",
			host.value,
			"a fenced command is handed no token for one",
			why(host.unread && whyNoChangeHost(host.unread)),
		),
		hostTokenSaid(token.value, whyNoToken, host.value !== undefined),
		said(
			"The launcher's key command",
			command.value && commandNamed(command.value),
			"a host with no key in its environment resolves none",
			why(command.unread && whyNoTokenCommand(command.unread)),
		),
		roomSaid(room.value, why(room.unread && whyNoRoom(room.unread))),
	];
}

/**
 * Where a cloud machine keeps what its sessions share, on its line:
 * its root, the bare repository that marks it, how many further
 * folders of repositories it tells, the path its trees are reached
 * by from a home and the opening its machines' names have. Untold, or unread for `why`, it says the layout held
 * before a config could tell one
 * (`lib/internal/room/layout-told-before.ts`), since that is what the
 * machine then goes by. Told another root on a machine the layout
 * held before marks, it says so: no fence keeps the work folder under
 * a root the config no longer tells.
 */
function roomSaid(told: RoomTold | undefined, why: string | undefined): string {
	const label = "Where a cloud machine keeps what its sessions share";
	const further = (count: number) => {
		if (count === 0) return "no further folder";
		return count === 1 ? "1 further folder" : `${count} further folders`;
	};
	const named = (machines: string | undefined) =>
		machines === undefined
			? "no cloud machine known by its name"
			: `a cloud machine known by a name that opens ${machines}`;
	const reached = (link: readonly string[] | undefined) =>
		link === undefined
			? "its trees reached from no home"
			: `its trees reached from a home by ~/${link.join("/")}`;
	const where = ({ root, store, repositories, machines, link }: RoomTold) =>
		`under ${root}, marked by ${store} there, with ${further(repositories.length)} of repositories, ${reached(link)}, and ${named(machines)}`;
	const held = roomBefore();
	if (told !== undefined) {
		const left =
			told.root !== held.root && roomWorkFolder(undefined, held) !== undefined
				? `. This machine is laid out as it was before a config could say, under ${held.root}, and no fence keeps the work folder there while the config tells another root: tell ${held.root} as the root, or move what the machine's sessions share`
				: "";
		return `${label}: ${where(told)}${left}`;
	}
	const before = `so as it was before a config could say, ${where(held)}`;
	return why === undefined
		? `${label}: none told, ${before}`
		: `${label}: none read, since ${why}, ${before}`;
}

/**
 * How the change host's token is asked, on its line: the program,
 * never its words, the one folder it is looked for in and the two
 * names a command is handed. Untold, it says so of what was asked
 * before a config could say
 * (`lib/internal/sandbox/host-token-told-before.ts`), since that is
 * what then runs as the person; unread for `why`, that no token is
 * handed on; and where the machine isn't `hosted`, no change host
 * read, that nothing is asked whatever is told.
 */
function hostTokenSaid(
	told: HostTokenTold | undefined,
	why: string | undefined,
	hosted: boolean,
): string {
	const label = "How the change host's token is asked";
	const how = ({ command, variables }: HostTokenTold) =>
		`by ${commandNamed(command)}, looked for in ${HOST_TOKEN_FOLDER} alone, and handed on as ${variables.token} and ${variables.host}`;
	const unasked = hosted
		? ""
		: ", though nothing is asked while no change host is read";
	if (told !== undefined) return `${label}: ${how(told)}${unasked}`;
	if (why !== undefined) {
		return `${label}: none read, since ${why}, so a fenced command is handed no token for one`;
	}
	return `${label}: none told, so as it was before a config could say, ${how(HOST_TOKEN_BEFORE)}${unasked}`;
}

/** Report the resolved config path and effective values. */
async function configReport(): Promise<QuestResult> {
	const configPath = packageConfigPath();
	const loaded = await loadPackageConfig(configPath);
	const section = loaded.ok
		? getSection(loaded.config, QUEST_WORKFLOW_SLUG, parseQuestWorkflowConfig)
		: { value: {} as QuestWorkflowConfig, warning: loaded.error };
	const summary = summarizeQuestConfig({
		config: section.value,
		configPath,
		dataDir: dataDir("quest-workflow"),
	});

	const lines = [
		`Config file: ${summary.configPath}`,
		`Hyphae root: ${summary.questsRoot} (${summary.questsRootSource})`,
		`Auto-load from cwd: ${summary.autoloadFromCwd} (${summary.autoloadFromCwdSource})`,
		`Spawn into a host: ${summary.spawnHost} (${summary.spawnHostSource})`,
		`Start into a host: ${summary.startHost} (${summary.startHostSource})`,
	];
	const place = await settledWorkplace(async () => loaded);
	const home = homedir();
	lines.push(
		ownMachineSaid(place),
		timedProjectsSaid(place),
		...heavySaid(settledHeavy(loaded)),
		hiddenSaid(
			machineHidden(home),
			home,
			askedSandbox(process.env, SANDBOX_NAMES).name !== undefined,
		),
		...launcherFactsSaid(ownConfig()),
	);
	if (section.warning) lines.push(`Warning: ${section.warning}`);
	lines.push(`A hypha's own: ${USAGE}`);

	return ok(lines.join("\n"), { summary, warning: section.warning });
}
