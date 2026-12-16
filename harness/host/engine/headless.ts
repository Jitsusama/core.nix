/**
 * A hosted conversation with no screen, bound as pi's RPC mode binds
 * one: its extensions get no interface, and what they ask of pi's
 * command context (a new session, a fork, a reload, an end) goes to the
 * runtime or the host that holds it. Its session is marked as drawing
 * nothing, so what it would have drawn is said where its machine's
 * node reads it (lib/internal/session/no-screen.ts).
 *
 * Every conversation of a host without screens is bound so, and in a
 * host with them the one whose launch asks for no screen of pi's
 * (lib/internal/session/screen-variable.ts), beside the others.
 */
import { boundWithNoScreen } from "../../lib/internal/session/no-screen.ts";
import type { AgentSessionRuntime } from "./pi-session.ts";
import type { SessionHost } from "./session-host.ts";

/** What pi says of an error an extension threw, as its runner reports it. */
export interface ExtensionFailure {
	readonly extensionPath: string;
	readonly event: string;
	readonly error: string;
	readonly stack?: string;
}

/**
 * The journal's line for an extension's error: which extension, in which
 * event, and the extension's own stack when pi kept it, since a stack made
 * here would only say where the host passed it on.
 */
export function extensionErrorLine(failure: ExtensionFailure): string {
	const where = `Extension error (${failure.extensionPath}, ${failure.event})`;
	return `${where}: ${failure.stack ?? failure.error}`;
}

/** How many of one conversation's throws the journal is told of. */
const FAULTS_REPORTED = 2;

/** What an engine's conversations bound with no interface threw where nothing caught it. */
export interface HeadlessFaults {
	/** The conversation `sessionId` is bound with no interface. */
	bound(sessionId: string): void;
	/**
	 * Contain what the conversation `sessionId` threw where nothing
	 * caught it, saying whether it was bound so. It has no screen whose
	 * extensions could come down, so the first throws are reported and
	 * both it and the host carry on: plain pi would have ended, and a
	 * host that stopped for it would park every other conversation it
	 * holds.
	 */
	faulted(sessionId: string, error: unknown): boolean;
}

/**
 * Count, for one engine, the throws each conversation it bound with no
 * interface has had contained, telling `report` of the first. A count
 * is kept past its conversation's close, so a timer it left behind
 * that throws later is still its own and no reason to stop the host.
 */
export function headlessFaults(
	report: (error: unknown) => void,
): HeadlessFaults {
	const contained = new Map<string, number>();
	return {
		bound(sessionId) {
			if (!contained.has(sessionId)) contained.set(sessionId, 0);
		},
		faulted(sessionId, error) {
			const faults = contained.get(sessionId);
			if (faults === undefined) return false;
			contained.set(sessionId, faults + 1);
			if (faults < FAULTS_REPORTED)
				report(
					new Error(
						`Conversation ${sessionId}, which has no screen, threw where nothing caught it; it and the host carry on`,
						{ cause: error },
					),
				);
			return true;
		},
	};
}

/**
 * Bind a conversation's extensions with no interface, as pi's RPC mode
 * does; the engine binds again after each replacement. `faults`, where
 * its engine counts them, is told the session bound.
 */
export async function bindHeadless(
	runtime: AgentSessionRuntime,
	host: Pick<SessionHost, "close" | "reload">,
	report: (error: unknown) => void,
	faults?: Pick<HeadlessFaults, "bound">,
): Promise<void> {
	const session = runtime.session;
	const sessionId = session.sessionId;
	// Before its extensions are bound, so the first panel one raises is said.
	boundWithNoScreen(sessionId);
	faults?.bound(sessionId);
	await session.bindExtensions({
		mode: "rpc",
		commandContextActions: {
			waitForIdle: () => runtime.session.waitForIdle(),
			newSession: (next) => runtime.newSession(next),
			fork: (entryId, next) => runtime.fork(entryId, next),
			navigateTree: (targetId, next) =>
				runtime.session.navigateTree(targetId, next),
			switchSession: (path, next) => runtime.switchSession(path, next),
			reload: () =>
				host.reload(runtime.session.sessionId, {
					reason: "an extension asked",
				}),
		},
		shutdownHandler: () => {
			host
				.close(sessionId, "an extension ended the conversation")
				.catch(report);
		},
		onError: (error) => report(extensionErrorLine(error)),
	});
}
