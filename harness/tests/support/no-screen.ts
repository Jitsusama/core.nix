/**
 * A case's session bound with no screen of pi's, as its host binds one
 * (lib/internal/session/no-screen.ts), and forgotten once the case
 * ends, so the case after it runs in a session pi draws whether or not
 * this one passed.
 */

import { onTestFinished } from "vitest";
import {
	boundWithNoScreen,
	forgetNoScreen,
} from "../../lib/internal/session/no-screen.ts";

/** Bind the running case's session with no screen of pi's, until the case ends. */
export function bindNoScreen(): void {
	boundWithNoScreen();
	onTestFinished(() => forgetNoScreen());
}
