// The find's line: one line under the head that shows when it is asked for,
// narrows the page to the cells named like what it holds, and goes when it
// holds nothing and focus has left it. Return goes to the first cell found,
// and Escape lets go of the name.

import type { Layer } from "../../local-sites/kit/walk.ts";
import { found } from "./outline.ts";
import type { Web } from "./web.ts";

/** What the find asks of the page. */
interface FinderAsks {
  /** The name being found changed. */
  readonly changed: () => void;
  /** Return was pressed: go to the first cell found. */
  readonly first: () => void;
  /** Gives the keys back to the page. */
  readonly back: () => void;
}

/** The find's line and the name it holds. */
class Finder {
  readonly #line: HTMLElement;
  readonly #field: HTMLInputElement;
  readonly #asks: FinderAsks;
  #query = "";

  /** Wires the field in `line` to what it `asks` of the page. */
  constructor(line: HTMLElement, field: HTMLInputElement, asks: FinderAsks) {
    this.#line = line;
    this.#field = field;
    this.#asks = asks;
    field.addEventListener("input", () => {
      this.#query = field.value;
      asks.changed();
    });
    field.addEventListener("blur", () => this.#show());
    field.addEventListener("keydown", (event) => {
      if (event.key !== "Enter" && event.key !== "Escape") {
        return;
      }
      event.preventDefault();
      asks.back();
      if (event.key === "Escape") {
        this.letGo();
      } else {
        this.#show();
        asks.first();
      }
    });
  }

  /** The name being found, or nothing. */
  get query(): string {
    return this.#query;
  }

  /** The marks of `web` named like what is being found, or none while nothing is. */
  found(web: Web): Set<string> | null {
    if (this.#query.trim() === "") {
      return null;
    }
    const marks = [...web.marks.values()].filter(
      (mark) => mark.cell !== null && found(mark.cell, this.#query),
    );
    return new Set(marks.map((mark) => mark.id));
  }

  /** Shows the line and takes the keys, what it holds selected. */
  open(): void {
    this.#line.hidden = false;
    this.#field.focus();
    this.#field.select();
  }

  /** The name being found as a layer minus steps out of: let go of. */
  get layer(): Layer {
    return [() => this.#query !== "", () => this.letGo()];
  }

  /** Lets go of the name being found, so the page shows what it did. */
  letGo(): void {
    if (this.#query !== "") {
      this.#query = "";
      this.#field.value = "";
      this.#asks.changed();
    }
    this.#show();
  }

  /** Shows the line, or hides it once it holds nothing and focus has left it. */
  #show(): void {
    this.#line.hidden = this.#query === "" && document.activeElement !== this.#field;
  }
}

export { Finder };
