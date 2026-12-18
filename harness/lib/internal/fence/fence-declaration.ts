/**
 * The fence a spawned session says it may run in, which the node judges
 * where it may go by. A session reading a stranger's text, or holding
 * the desktop's own credentials, is strict; one that does neither may
 * say fence, and the node may then start it on another machine under a
 * strict parent (ISXEG8 [8c12af57], [28705b1b]). Nothing is inferred:
 * the spawn's word wins, then its quest's. Nothing can be declared
 * looser than the fence.
 *
 * A spawn nobody declared a fence for tells the node what it truly
 * runs, from "default", which the node never trusts to lower anything
 * (ISXEG8 [8d401568]): strict under a strict parent, which its child
 * keeps; the fence where the fence's first stage takes it; otherwise
 * none. Taking every spawn's credentials is the staged rollout's, not
 * this.
 *
 * One start is declared for: a fresh pi an agent's spawn starts on the
 * person's own machine, which nobody declared a fence for, declares the
 * fence (`defaultedAtHome`), unless its starter says none and why
 * (`noneAsked`), which fence-begun.ts lists. A room's sessions are
 * fenced by its launcher and a reopen keeps what it began with, so
 * neither is touched.
 */

/** The fences a spawn may declare. */
export const DECLARED_FENCES = ["fence", "strict"] as const;

/** A fence a spawn may declare. */
export type DeclaredFence = (typeof DECLARED_FENCES)[number];

/** Who declared it: the spawn's call, its quest's README, or nobody. */
export type FenceSource = "spawn" | "quest" | "default";

/** What a session's commands run in, as the node's Kind names it. */
export type FenceKind = "none" | DeclaredFence;

/** The fence a spawn tells the node it runs in, and who said so. */
export interface FenceDeclaration {
	readonly kind: FenceKind;
	readonly from: FenceSource;
}

/** Where a spawn nobody declared a fence for starts, and under whom. */
export interface UndeclaredStart {
	/** The environment of the session spawning it. */
	readonly parent: Readonly<Record<string, string | undefined>>;
	/** Whether the fence's first stage takes it, here. */
	readonly staged: boolean;
}

/**
 * What a spawn nobody declared a fence for runs: strict when the session
 * spawning it runs strict, since its child keeps that, the fence when the
 * first stage takes it, and none otherwise. A terminal launched as a new
 * process inherits the spawner's own `PI_SANDBOX`, so a fenced session's
 * child may run the fence while this says none: less than runs, which
 * the node's judge never trusts, rather than more.
 */
export function undeclaredRuns(start: UndeclaredStart): FenceKind {
	if (start.parent.PI_SANDBOX?.trim() === "strict") return "strict";
	return start.staged ? "fence" : "none";
}

/**
 * ISXEG8's two tests, which a spawn passes before it may declare
 * fence; a refusal to declare one repeats them. The words are ISXEG8's
 * but for two: where theirs named the machine and a place of work's
 * repository, this says each one's role, since the package names neither.
 */
export const FENCE_TESTS =
	"Declare fence only when both hold: (1) it needs none of the credentials of the person's own machine: its TPM keys, the agents' proxy, or Joel's gcloud or his push to a place of work's repository; (2) its work reads no stranger's text: other people's PRs and issues, Slack, email, or web pages beyond docs. Strict when unsure.";

/** The word a starter says for no fence, on the person's own machine. */
export const NONE = "none";

/** How a spawn nobody declared a fence for starts, for the default. */
export interface HomeStart {
	/** Whether this machine is a room, whose launcher fences its sessions. */
	readonly room: boolean;
	/**
	 * Whether this machine says pi fences itself: its node refuses a pi
	 * started in the fence by name, so the default would start nothing.
	 */
	readonly fencesItself: boolean;
	/** Whether it starts on this machine. */
	readonly here: boolean;
	/** Whether it starts a fresh pi: no reopen, and pi alone. */
	readonly fresh: boolean;
}

/**
 * `declaration` for a start an agent's spawn makes: where nobody
 * declared a fence and it would run none, a fresh pi on the person's
 * own machine declares the fence, as its spawn's own word. A room, a
 * machine that says pi fences itself, a start on another machine, a
 * reopen and a command that isn't pi stay as they were, and so does
 * anything declared or strict.
 */
export function defaultedAtHome(
	declaration: FenceDeclaration,
	start: HomeStart,
): FenceDeclaration {
	if (declaration.from !== "default" || declaration.kind !== "none") {
		return declaration;
	}
	const fencedAlready = start.room || start.fencesItself;
	return fencedAlready || !start.here || !start.fresh
		? declaration
		: { kind: "fence", from: "spawn" };
}

/** What a spawn's word for no fence comes to. */
export type NoneRead =
	| { readonly ok: true; readonly why: string }
	| { readonly ok: false; readonly refusal: string };

/**
 * Whether a spawn whose call says `none` may start with no fence, and
 * why it says so; nothing where the call says another word or none at
 * all. None is its starter's to say with a reason, never from `inside`
 * a sandbox, which starts nothing outside one, and never over a fence
 * its hypha declares, which only tightens.
 */
export function noneAsked(
	fenceWord: string | undefined,
	asked: {
		readonly why: string | undefined;
		readonly quest: unknown;
		readonly inside: DeclaredFence | undefined;
	},
): NoneRead | undefined {
	if (fenceWord?.trim() !== NONE) return undefined;
	if (asked.inside !== undefined) {
		return {
			ok: false,
			refusal: `Nothing was started: this session's commands run in the ${asked.inside} sandbox, and a session in a sandbox starts nothing outside one. Ask the cell that started this one, by address, to start it.`,
		};
	}
	if (asked.quest !== undefined) {
		return {
			ok: false,
			refusal: `Nothing was started: its hypha's README says fence: ${JSON.stringify(asked.quest)}, which a spawn's word never loosens. Take it off with need-remove and fence first, where its work truly needs none.`,
		};
	}
	const why = asked.why?.trim();
	return why
		? { ok: true, why }
		: {
				ok: false,
				refusal:
					"Nothing was started: fence none needs its why, in reason: what the session needs that the agent fence refuses. It is kept beside the session, and `pi-fence census` says it.",
			};
}

/** Whether `word` names a fence a spawn may declare. */
export function isDeclaredFence(word: unknown): word is DeclaredFence {
	return DECLARED_FENCES.some((fence) => fence === word);
}

/** What declaring `fenceWord` and `questWord` comes to, or why not. */
export type DeclarationRead =
	| { readonly ok: true; readonly declaration: FenceDeclaration }
	| { readonly ok: false; readonly refusal: string };

/**
 * The fence a spawn declares: the word its call gives, else the word its
 * quest's README gives, else what it `runs` undeclared. A word that
 * names no fence a spawn may declare is refused, never read as one,
 * since a typo read as fence would let a strict session out and one
 * read as strict would hide the mistake.
 */
export function fenceDeclared(
	fenceWord: string | undefined,
	questWord: unknown,
	runs: FenceKind,
): DeclarationRead {
	const spawn = fenceWord?.trim();
	if (spawn) {
		return isDeclaredFence(spawn)
			? { ok: true, declaration: { kind: spawn, from: "spawn" } }
			: {
					ok: false,
					refusal: `fence is fence or strict, not "${spawn}". ${FENCE_TESTS}`,
				};
	}
	if (questWord === undefined) {
		return { ok: true, declaration: { kind: runs, from: "default" } };
	}
	return isDeclaredFence(questWord)
		? { ok: true, declaration: { kind: questWord, from: "quest" } }
		: {
				ok: false,
				refusal: `The hypha's README says fence: ${JSON.stringify(questWord)}, which is neither fence nor strict; set it with need-add and fence, or name fence on the spawn.`,
			};
}

/**
 * The `PI_SANDBOX` a fresh child is given for `declaration`: the kind
 * declared, and strict for an undeclared child of a strict parent, which
 * a host, a held start or a window kitty opens would otherwise not hand
 * on. Any other undeclared
 * child gets none, so its commands run as the fence's stage says rather
 * than every spawn losing its credentials at once.
 */
export function sandboxFor(
	declaration: FenceDeclaration,
): DeclaredFence | undefined {
	if (declaration.from !== "default") {
		return isDeclaredFence(declaration.kind) ? declaration.kind : undefined;
	}
	return declaration.kind === "strict" ? "strict" : undefined;
}

/** How a spawn starts, as far as what it runs goes. */
export interface SpawnSettled {
	/** Whether the first stage listed it, or would on a dry run. */
	readonly staged: boolean;
	/** Whether what starts it carries the stage's token to it. */
	readonly carried: boolean;
	/** Whether it reopens a session, which is given no sandbox. */
	readonly reopens: boolean;
	/** Whether what it runs is pi, the one program the fence's variables reach. */
	readonly pi: boolean;
	/**
	 * Whether a declared fence reaches it with the mark that keeps it from
	 * the spawned pi's lift (fence-lifted.ts).
	 */
	readonly kept: boolean;
}

/** What a spawn runs given no sandbox, claimed by nobody's word. */
export const UNFENCED: FenceDeclaration = { kind: "none", from: "default" };

/**
 * `declaration` once it is known how the spawn starts. A reopen is given
 * no sandbox, and a command that isn't pi reads none of the fence's
 * variables, so whatever was declared, each claims none rather than a
 * fence it may not run; an undeclared fence the stage didn't list, or
 * listed under a token nothing carries to it, runs none too, and so does
 * a declared one whose mark didn't reach it, since its pi lifts it. Claiming
 * less than runs is safe, since the node's judge trusts no default; more
 * would have it trust a fence that isn't there (ISXEG8 [8d401568]).
 */
export function declarationSettled(
	declaration: FenceDeclaration,
	settled: SpawnSettled,
): FenceDeclaration {
	if (settled.reopens || !settled.pi) return UNFENCED;
	if (declaration.kind !== "fence") return declaration;
	const lost =
		declaration.from === "default"
			? !settled.staged || !settled.carried
			: !settled.kept;
	return lost ? UNFENCED : declaration;
}

/**
 * The declaration said in a sentence, for a spawn's answer. A sandbox
 * `handed` on past what is claimed is said beside the claim, as handed
 * but not sure to hold, with only the reasons that can lift it: strict,
 * which no pi lifts, is unsure only in a program other than pi.
 */
export function declarationSaid(
	declaration: FenceDeclaration,
	handed?: DeclaredFence,
): string {
	if (handed && handed !== declaration.kind) {
		const notPi =
			"a program other than pi, a realm's own agent included, may not read it";
		const why =
			handed === "strict"
				? notPi
				: `an older pi, as another machine may run, or a Mac may lift it, and ${notPi}`;
		return `It is handed the ${handed} sandbox, but claimed as unfenced, since nothing here is sure it holds where it starts: ${why}.`;
	}
	const by =
		declaration.from === "spawn"
			? "as the spawn declared"
			: declaration.from === "quest"
				? "as its hypha declares"
				: "declared by nobody";
	const runs = declaration.kind === "none" ? "unfenced" : declaration.kind;
	return `It runs ${runs}, ${by}.`;
}
