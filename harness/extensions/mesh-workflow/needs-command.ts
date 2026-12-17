/**
 * /needs: what waits on the person, in the window he is in, and the acts
 * he can take on it there (Joel, 24 November: "any interface i'm in
 * should be directly engagable to a meaningful level"). He picks a cell
 * that needs him, reads its want whole with the answers it offers, and
 * goes to it on his yes, where he answers it as the launcher lets him;
 * or picks a look and opens or clears it; or picks a to-do a session
 * has waiting on him and marks it done, puts it off or goes to its
 * session.
 *
 * A to-do's done is given as the launcher's row gives it, by the ask
 * the desktop's to-do daemon laid on that to-do's record, so the
 * daemon keeps it and hands it to the to-do's session
 * (lib/mesh/to-do-desk.ts). A machine with no such daemon offers no
 * done: he goes to the to-do's session and says it there. A put-off
 * is kept in a file here, on every machine, and given to the daemon
 * too where its record offers it (lib/mesh/to-dos-put-off.ts).
 *
 * Only he runs it: a command is typed, never called by the model, and
 * the model's own tool for this (person_needs) only reads. Answering a
 * want from here waits on the node taking a person's word from a pi
 * session (KP0L6A, 24 November), so going to the cell is how he answers
 * for now.
 */

import { hostname } from "node:os";
import type {
	ExtensionAPI,
	ExtensionUIContext,
} from "@earendil-works/pi-coding-agent";
import { cellLink } from "../../lib/mesh/cell-link.ts";
import { clearLook, type Look, openLook } from "../../lib/mesh/looks/looks.ts";
import { outsideTargetRefusal } from "../../lib/mesh/looks/target.ts";
import type { Need } from "../../lib/mesh/needs.ts";
import { oneLine } from "../../lib/mesh/one-line.ts";
import type { PersonToDo } from "../../lib/mesh/person-to-dos.ts";
import type { SaidTo } from "../../lib/mesh/said-to.ts";
import {
	type DeskToDo,
	deskActs,
	deskTells,
} from "../../lib/mesh/to-do-desk.ts";
import { keepPutOff } from "../../lib/mesh/to-dos-put-off.ts";
import {
	lookLine,
	needLine,
	saidLine,
	type ToDosAt,
	toDoLine,
	whatWaits,
	whollyRead,
	YOU_SAID_ELSEWHERE,
} from "./tools/person.ts";

/** How long opening a link may take before it counts as failed. */
const OPEN_TIMEOUT_MS = 10_000;

/** What /needs acts through. */
export interface NeedsDeps {
	readonly exec: ExtensionAPI["exec"];
	/** The person's looks folder, when this pi keeps one. */
	readonly looks: string | undefined;
	readonly ui: Pick<ExtensionUIContext, "select" | "confirm" | "notify">;
	readonly now?: () => number;
	/** This machine's short name, for a cell that names none. */
	readonly machine?: string;
	/**
	 * The environment, which says whether this machine names a worker
	 * socket, and whether it has a display to open a window on.
	 */
	readonly env?: NodeJS.ProcessEnv;
	/** Where his word on a to-do is kept and given on this machine. */
	readonly toDos?: ToDosAt;
}

/** A to-do he can pick, with what this machine's to-do daemon tells of it. */
interface ToDoRow {
	readonly toDo: PersonToDo;
	readonly told: DeskToDo | undefined;
}

/**
 * One row he can pick: a cell's want, a look, a to-do a session has
 * waiting on him, or what he said to one.
 */
type Row =
	| { readonly label: string; readonly need: Need }
	| { readonly label: string; readonly look: Look }
	| ({ readonly label: string } & ToDoRow)
	| { readonly label: string; readonly said: SaidTo };

/** The acts a look offers. */
const OPEN = "Open it";
const GO = "Go to the session that pointed";
const CLEAR = "Clear it";
const LEAVE = "Leave it";

/** The acts a to-do offers, named as the launcher's row names them. */
const MARK_DONE = "Mark it done";
const PUT_OFF = "Put it off";
const GO_TO_DO = "Go to its session";

/**
 * The to-do daemon's refusals that say the list he picked from is
 * stale: another saying stands under the key, or none does.
 */
const STALE: ReadonlySet<string> = new Set(["changed", "unknown-item"]);

/** Show what waits on the person, and take the act he picks. */
export async function needsCommand(deps: NeedsDeps): Promise<void> {
	const now = deps.now?.() ?? Date.now();
	const waits = await whatWaits(
		deps.exec,
		deps.looks,
		now,
		undefined,
		undefined,
		deps.env,
		deps.toDos,
	);
	// A read that failed is said, never shown as nothing waiting.
	if (!waits.needs.ok) {
		deps.ui.notify(
			`The cells couldn't be read: ${waits.needs.reason}`,
			"warning",
		);
	}
	if (!waits.looks.ok) {
		deps.ui.notify(
			`Your look list couldn't be read: ${waits.looks.reason}`,
			"warning",
		);
	}
	if (!waits.said.ok) {
		// A node that keeps none of it failed at nothing, so it is no warning.
		if (waits.said.elsewhere) {
			deps.ui.notify(YOU_SAID_ELSEWHERE, "info");
		} else {
			deps.ui.notify(
				`What you said couldn't be read: ${waits.said.reason}`,
				"warning",
			);
		}
	}
	if (waits.toDos && !waits.toDos.ok) {
		deps.ui.notify(
			`The sessions' to-dos couldn't be read: ${waits.toDos.reason}`,
			"warning",
		);
	}
	const needs = waits.needs.ok ? waits.needs.needs : [];
	const looks = waits.looks.ok ? waits.looks.looks : [];
	const toDos = waits.toDos?.ok ? waits.toDos : undefined;
	const opens = opensWindows(deps.env ?? process.env);
	const rows: Row[] = [
		...needs.map((need) => ({
			label: needLine(need, now, need.answeredOn !== undefined && !opens),
			need,
		})),
		...looks.map((look) => ({ label: `Look: ${lookLine(look)}`, look })),
		...(toDos?.toDos ?? []).map((toDo) => ({
			label: `To-do: ${toDoLine(toDo, now)}`,
			toDo,
			told: deskTells(toDos?.desk, toDo),
		})),
		...(waits.said.ok ? waits.said.said : []).map((said) => ({
			label: `You said ${saidLine(said, now)}`,
			said,
		})),
	].map((row, index) => ({ ...row, label: `${index + 1}. ${row.label}` }));
	if (rows.length === 0) {
		if (whollyRead(waits)) deps.ui.notify("Nothing waits on you.", "info");
		return;
	}
	const picked = await deps.ui.select("What waits on you", [
		...rows.map((row) => row.label),
	]);
	const row = rows.find((one) => one.label === picked);
	if (!row) return;
	if ("need" in row) {
		const { need } = row;
		// An ask answered on another machine is gone to where a window of
		// it opens; where none does, its row said so and a pick does nothing.
		if (need.answeredOn !== undefined && !opens) return;
		if (await goesOn(deps, need)) {
			await goTo(deps, need.name, need.answeredOn ?? need.machine);
		}
		return;
	}
	if ("said" in row) {
		await goTo(deps, row.said.address, row.said.machine);
		return;
	}
	if ("toDo" in row) {
		await actOnToDo(deps, row);
		return;
	}
	await actOnLook(deps, row.look);
}

/**
 * Take the act he picks on a to-do. Where this machine can keep no
 * word of his on it, neither a done nor a put-off, the row goes to
 * the to-do's session as a cell's want does.
 */
async function actOnToDo(deps: NeedsDeps, row: ToDoRow): Promise<void> {
	const { toDo, told } = row;
	const done = deps.toDos?.desk ? told?.asks.done : undefined;
	const words = deps.toDos?.words;
	if (done === undefined && words === undefined) {
		await goTo(deps, toDo.saidBy, toDo.saidOn);
		return;
	}
	const why = toDo.toDo.why ? `: ${toDo.toDo.why}` : "";
	const act = await deps.ui.select(`${toDo.toDo.title}${why}`, [
		...(done ? [MARK_DONE] : []),
		...(words === undefined ? [] : [PUT_OFF]),
		GO_TO_DO,
		LEAVE,
	]);
	if (act === GO_TO_DO) {
		await goTo(deps, toDo.saidBy, toDo.saidOn);
	} else if (act === MARK_DONE && done && deps.toDos?.desk) {
		const acted = await deskActs(deps.toDos.desk, done);
		if (acted.ok) {
			deps.ui.notify(
				`Marked done: this machine's to-do daemon keeps it and tells ${toDo.saidBy}.`,
				"info",
			);
		} else if (STALE.has(acted.code ?? "")) {
			// The list is read again for him, never left for him to ask for.
			deps.ui.notify(
				"It wasn't marked done: the to-do changed or left since this list was read. Here is the list as it stands now.",
				"warning",
			);
			await needsCommand(deps);
		} else {
			deps.ui.notify(`It wasn't marked done: ${acted.reason}.`, "warning");
		}
	} else if (act === PUT_OFF && words !== undefined) {
		await putOff(deps, row, words);
	}
}

/**
 * Put a to-do off: kept in the file `words`, and given to this
 * machine's to-do daemon where its record offers the act, so the
 * launcher's list drops it too. The daemon's refusal changes nothing
 * here, where the word is kept already, and is said, since the
 * launcher's row then stands.
 */
async function putOff(
	deps: NeedsDeps,
	{ toDo, told }: ToDoRow,
	words: string,
): Promise<void> {
	try {
		const at = new Date(deps.now?.() ?? Date.now());
		keepPutOff(words, toDo.key, toDo.toDo, at);
	} catch (error) {
		deps.ui.notify(`It wasn't put off: ${oneLine(String(error))}`, "warning");
		return;
	}
	const acted =
		deps.toDos?.desk && told?.asks.notNow
			? await deskActs(deps.toDos.desk, told.asks.notNow)
			: undefined;
	if (acted === undefined || acted.ok) {
		deps.ui.notify(
			"Put off: it stays off this list until its session says it anew.",
			"info",
		);
	} else {
		deps.ui.notify(
			`Put off on this list alone, until its session says it anew: ${acted.reason}.`,
			"warning",
		);
	}
}

/**
 * Show `need`'s want whole, with the answers it offers, and answer
 * whether he goes to its cell. A cell whose want the node gave only a
 * line of has nothing more to show, and is gone to as it was. An ask
 * answered on another machine says which, and offers no answer here.
 */
async function goesOn(deps: NeedsDeps, need: Need): Promise<boolean> {
	if (need.asked === undefined && need.choices === undefined) return true;
	const about = need.title ? ` (${need.title})` : "";
	const offers = need.choices?.length
		? `It offers: ${need.choices.join(" · ")}. `
		: "";
	const where = need.answeredOn === undefined ? "" : `on ${need.answeredOn}, `;
	return deps.ui.confirm(
		`Go to ${need.name}${about}?`,
		`${need.asked ?? need.asks}\n\n${offers}You answer it ${where}in its window.`,
	);
}

/**
 * Whether this machine opens a window: it has a desktop's display, as
 * a machine with no desktop, a Mac among them, has none of these.
 */
function opensWindows(env: NodeJS.ProcessEnv): boolean {
	return Boolean(env.WAYLAND_DISPLAY || env.DISPLAY);
}

/** Take the act he picks on `look`. */
async function actOnLook(deps: NeedsDeps, look: Look): Promise<void> {
	if (!deps.looks) return;
	const cell = look.cell ?? look.address;
	const acts = [OPEN, ...(cell ? [GO] : []), CLEAR, LEAVE];
	// The target shows, since an agent chose it and he opens it as himself.
	const act = await deps.ui.select(
		`${oneLine(look.title)}: ${oneLine(look.target)}`,
		acts,
	);
	if (act === OPEN) {
		const refused = unopenable(look);
		if (refused !== undefined) {
			deps.ui.notify(refused, "warning");
			return;
		}
		const opened =
			look.kind === "terminal"
				? await goTo(deps, cell ?? look.target, undefined)
				: await open(deps, look.target);
		if (opened) openLook(deps.looks, look.id);
	} else if (act === GO && cell) {
		await goTo(deps, cell, undefined);
	} else if (act === CLEAR) {
		const cleared = clearLook(deps.looks, look.id);
		deps.ui.notify(
			cleared
				? "Cleared: it's off your look list."
				: "It had already left your look list.",
			"info",
		);
	}
}

/**
 * Why a look can't be opened from here, or nothing when it can. A look
 * file is read back as any process left it, so its target is checked
 * again, by the rule a look read from another machine is held to (see
 * outsideTargetRefusal), but for a terminal, which is gone to by its
 * cell and never opened.
 */
function unopenable(look: Look): string | undefined {
	if (look.kind === "terminal") return undefined;
	const refused = outsideTargetRefusal(look.kind, look.target);
	return refused
		? `It wasn't opened, not by ${oneLine(look.target)}: ${refused}`
		: undefined;
}

/**
 * Go to the cell `address` on `machine`, its window raised or opened, by
 * the link the map and the launcher go by. Answers whether it went.
 */
async function goTo(
	deps: NeedsDeps,
	address: string,
	machine: string | undefined,
): Promise<boolean> {
	const on = machine ?? deps.machine ?? hostname().split(".")[0] ?? "";
	const link = cellLink(address, on);
	if (link === undefined) {
		deps.ui.notify(
			`It wasn't opened: ${oneLine(address)} on ${oneLine(on) || "no machine"} isn't a cell the map can go to.`,
			"warning",
		);
		return false;
	}
	return open(deps, link);
}

/** Open `target` as the desktop opens it. Answers whether it opened. */
async function open(deps: NeedsDeps, target: string): Promise<boolean> {
	try {
		const ran = await deps.exec("xdg-open", [target], {
			timeout: OPEN_TIMEOUT_MS,
			cwd: "/",
		});
		// pi's exec answers a run its clock killed with code 0.
		if (ran.code === 0 && !ran.killed) return true;
		deps.ui.notify(
			ran.killed
				? `It didn't open within ${OPEN_TIMEOUT_MS / 1000} s: ${target}`
				: `It didn't open (${ran.code}): ${oneLine(ran.stderr) || target}`,
			"warning",
		);
	} catch (error) {
		deps.ui.notify(`It didn't open: ${oneLine(String(error))}`, "warning");
	}
	return false;
}
