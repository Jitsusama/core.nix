// New work's line as the page carries it out: one line under the head that
// shows when it is asked for, Joel's words in it, and a tick saying which
// cell it starts from where one is open. Return hands the words to the
// launcher's Start New Work as a link, and nothing starts until he presses
// Return there. What the line offers and what Return comes to are
// sprout.ts's; this only writes them into the page.

import type { Layer } from "../../local-sites/kit/walk.ts";
import {
  FULL_WORDS,
  handedWords,
  type Kept,
  LONGEST_WORDS,
  type Offer,
  offered,
  returned,
} from "./sprout.ts";

/** The parts of the page new work's line is written in. */
interface WorkParts {
  readonly line: HTMLFormElement;
  readonly words: HTMLInputElement;
  readonly fromLine: HTMLElement;
  readonly from: HTMLInputElement;
  readonly fromWords: HTMLElement;
}

/** What the line asks of the page. */
interface WorkAsks {
  /** The cell open now, by its address, or none. */
  readonly open: () => string | null;
  /** Whether a cell is still on the map. */
  readonly stands: (address: string) => boolean;
  /** What a cell is called. */
  readonly nameOf: (address: string) => string;
  /** Says `words` at the page's foot. */
  readonly say: (words: string) => void;
  /** Gives the keys back to the page once the line closes. */
  readonly back: () => void;
}

/** New work's line: opened by its key or its words at the foot, closed by Escape. */
class Work {
  readonly #parts: WorkParts;
  readonly #asks: WorkAsks;
  #kept: Kept | null = null;
  #offer: Offer = { from: null, kept: false };

  /** Wires the line in `parts` to what it `asks` of the page. */
  constructor(parts: WorkParts, asks: WorkAsks) {
    this.#parts = parts;
    this.#asks = asks;
    parts.words.maxLength = LONGEST_WORDS;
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
    parts.words.addEventListener("input", () => {
      parts.words.setCustomValidity("");
      if (parts.words.value.length >= LONGEST_WORDS) {
        asks.say(FULL_WORDS);
      }
      // New words over kept ones are new work, so they go from the cell open now.
      if (this.#offer.kept && parts.words.value !== this.#kept?.words) {
        this.#show();
      }
    });
  }

  /** Whether the line is open. */
  get open(): boolean {
    return !this.#parts.line.hidden;
  }

  /** The line as a layer minus steps out of: closed, its words kept in it until the page is left. */
  get layer(): Layer {
    return [() => this.open, () => this.close()];
  }

  /** Opens the line, the words kept to send again brought back, and takes the keys. */
  show(): void {
    const { line, words } = this.#parts;
    if (this.#kept !== null && words.value === "") {
      words.value = this.#kept.words;
    }
    this.#show();
    line.hidden = false;
    words.focus();
    words.select();
  }

  /** Closes the line, handing nothing on. */
  close(): void {
    this.#parts.line.hidden = true;
    this.#asks.back();
  }

  /** Writes what the line offers now: the cell it starts from, as a tick he can clear. */
  #show(): void {
    const { words, fromLine, from, fromWords } = this.#parts;
    const asked = { from: this.#asks.open(), kept: this.#kept, typed: words.value };
    this.#offer = offered(asked, this.#asks.stands);
    fromLine.hidden = this.#offer.from === null;
    if (this.#offer.from !== null) {
      from.checked = true;
      fromWords.textContent = `From ${this.#asks.nameOf(this.#offer.from)}`;
    }
  }

  /** Hands the words on, or says why no link can carry them. */
  #send(): void {
    const { words, from } = this.#parts;
    const origin = this.#offer.from !== null && from.checked ? this.#offer.from : null;
    const done = returned(words.value, origin);
    if (done.kind === "refused") {
      // Said where the words go, in the field's own bubble, until a word is typed.
      words.setCustomValidity(done.why);
      words.reportValidity();
      this.#asks.say(done.why);
      return;
    }
    // The link is the desktop's to follow, so it is pressed as one, and leaves nothing behind.
    const link = document.createElement("a");
    link.href = done.href;
    link.hidden = true;
    document.body.append(link);
    link.click();
    link.remove();
    this.#kept = done.kept;
    words.value = "";
    this.close();
    this.#asks.say(handedWords(origin === null ? null : this.#asks.nameOf(origin)));
  }
}

export type { WorkAsks, WorkParts };
export { Work };
