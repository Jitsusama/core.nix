// The line he talks to a session on: one line under the head, opened by a
// press on an opened cell's Talk, that says whom it is for. Return says his
// words to that session through the sites' server, which writes the steer
// as from him (acting.ts), and the line closes; Escape closes it and says
// nothing. The cell it was opened from stays the one it is for, whatever
// he opens meanwhile, since the line names it.

import type { Layer } from "../../local-sites/kit/walk.ts";

/** The most letters the line takes: well inside what the server lets a talk hold. */
const LONGEST_TALK = 1000;

/** What the map says of a Return on a line that holds no words. */
const NO_TALK = "Say something first; the line holds no words.";

/** The parts of the page the line is written in. */
interface TalkParts {
  readonly line: HTMLFormElement;
  readonly words: HTMLInputElement;
  /** Where the line says whom it is for. */
  readonly to: HTMLElement;
}

/** What the line asks of the page. */
interface TalkAsks {
  /** What a cell is called. */
  readonly nameOf: (address: string) => string;
  /** Says `words` to the session at `address`. */
  readonly send: (address: string, words: string) => void;
  /** Says `words` at the page's foot. */
  readonly say: (words: string) => void;
  /** Gives the keys back to the page once the line closes. */
  readonly back: () => void;
}

/** The line: opened for a session by its cell's Talk, closed by Return or Escape. */
class Talking {
  readonly #parts: TalkParts;
  readonly #asks: TalkAsks;
  #to: string | null = null;

  /** Wires the line in `parts` to what it `asks` of the page. */
  constructor(parts: TalkParts, asks: TalkAsks) {
    this.#parts = parts;
    this.#asks = asks;
    parts.words.maxLength = LONGEST_TALK;
    parts.line.addEventListener("submit", (event) => {
      event.preventDefault();
      this.#send();
    });
    parts.words.addEventListener("keydown", (event) => {
      if (event.key === "Escape") {
        event.preventDefault();
        this.close();
      }
    });
  }

  /** The line as a layer minus steps out of: closed, nothing said. */
  get layer(): Layer {
    return [() => !this.#parts.line.hidden, () => this.close()];
  }

  /** Opens the line for the session at `address`, and takes the keys. */
  show(address: string): void {
    const { line, words, to } = this.#parts;
    // Words left on the line were for the session it was last opened for.
    if (this.#to !== address) {
      words.value = "";
    }
    this.#to = address;
    to.textContent = `Say it to ${this.#asks.nameOf(address)}`;
    line.hidden = false;
    words.focus();
  }

  /** Closes the line, saying nothing; words typed stay on it for the same session. */
  close(): void {
    this.#parts.line.hidden = true;
    this.#asks.back();
  }

  /** Says the words to the session the line is for, or that it holds none. */
  #send(): void {
    const { words } = this.#parts;
    const said = words.value.trim();
    if (this.#to === null) {
      return;
    }
    if (said === "") {
      this.#asks.say(NO_TALK);
      return;
    }
    this.#asks.send(this.#to, said);
    words.value = "";
    this.close();
  }
}

export type { TalkAsks, TalkParts };
export { LONGEST_TALK, NO_TALK, Talking };
