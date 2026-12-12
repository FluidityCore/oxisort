/**
 * Turns a mod description into a tree of typed nodes that React renders.
 *
 * Understands Unity rich text (`<b>`, `<i>`, `<u>`, `<color=…>`, `<size=…>`),
 * the usual Workshop BBCode (`[b]`, `[url=…]`, `[list][*]`, `[h1]`…) and bare
 * URLs. The output is never HTML: tags it does not know stay as text, only
 * http(s) links survive, and `[img]` becomes a link instead of a remote image.
 */

import type { DescriptionMarkup } from "@/bindings";

export type RichNode =
  | { type: "text"; text: string }
  | { type: "format"; style: "bold" | "italic" | "underline" | "strike"; children: RichNode[] }
  | { type: "color"; color: string; children: RichNode[] }
  | { type: "size"; scale: number; children: RichNode[] }
  | { type: "link"; url: string; children: RichNode[] }
  | { type: "heading"; level: 1 | 2 | 3; children: RichNode[] }
  | { type: "list"; ordered: boolean; children: RichNode[] }
  | { type: "item"; children: RichNode[] }
  | { type: "rule" };

type Kind =
  | "bold"
  | "italic"
  | "underline"
  | "strike"
  | "color"
  | "size"
  | "url"
  | "img"
  | "list"
  | "item"
  | "heading"
  | "break"
  | "rule"
  | "ignored";

const COMMON: Record<string, Kind> = {
  b: "bold",
  i: "italic",
  u: "underline",
  s: "strike",
  strike: "strike",
  color: "color",
  size: "size",
  br: "break",
  p: "ignored",
};

/** Tags written in square brackets. Known but unformatted ones are dropped. */
const SQUARE_TAGS: Record<string, Kind> = {
  ...COMMON,
  url: "url",
  img: "img",
  list: "list",
  olist: "list",
  "*": "item",
  h1: "heading",
  h2: "heading",
  h3: "heading",
  h4: "heading",
  h5: "heading",
  h6: "heading",
  hr: "rule",
  quote: "ignored",
  code: "ignored",
  center: "ignored",
  left: "ignored",
  right: "ignored",
  spoiler: "ignored",
  noparse: "ignored",
  font: "ignored",
  previewyoutube: "ignored",
  table: "ignored",
  tr: "ignored",
  td: "ignored",
  th: "ignored",
};

/** Tags written in angle brackets (Unity rich text and a few HTML leftovers). */
const ANGLE_TAGS: Record<string, Kind> = {
  ...COMMON,
  material: "ignored",
  quad: "ignored",
  div: "ignored",
  span: "ignored",
};

/** Longest text between the brackets of a tag. */
const MAX_TAG_CHARS = 200;
/** Deepest nesting kept; deeper tags are shown as text. */
const MAX_DEPTH = 24;

interface Tag {
  name: string;
  kind: Kind;
  closing: boolean;
  value: string;
  length: number;
}

interface Frame {
  tag: Tag;
  children: RichNode[];
}

/** The tag that starts at `source[start]` (`[` or `<`), if it is a known one. */
function readTag(source: string, start: number): Tag | null {
  const square = source[start] === "[";
  const end = source.indexOf(square ? "]" : ">", start + 1);
  if (end < 0 || end - start > MAX_TAG_CHARS) return null;
  const inner = source.slice(start + 1, end);
  if (/[[<\n]/.test(inner)) return null;
  const closing = inner.startsWith("/");
  const head = closing ? inner.slice(1) : inner;
  const nameEnd = head.search(/[=\s]/);
  const name = (nameEnd < 0 ? head : head.slice(0, nameEnd)).toLowerCase();
  const table = square ? SQUARE_TAGS : ANGLE_TAGS;
  if (!Object.hasOwn(table, name)) return null;
  const rawValue = nameEnd >= 0 && head[nameEnd] === "=" ? head.slice(nameEnd + 1) : "";
  const value = rawValue.trim().replace(/^(["'])(.*)\1$/, "$2");
  return { name, kind: table[name] ?? "ignored", closing, value, length: end - start + 1 };
}

/** `raw` as a normalized http(s) URL, or null for anything else. */
export function safeHttpUrl(raw: string): string | null {
  const trimmed = raw.trim();
  if (!/^https?:\/\//i.test(trimmed)) return null;
  try {
    const url = new URL(trimmed);
    return url.protocol === "http:" || url.protocol === "https:" ? url.href : null;
  } catch {
    return null;
  }
}

/** A CSS color that is safe to pass to `style`: `#rgb`, `#rrggbb[aa]` or a name. */
function safeColor(raw: string): string | null {
  const value = raw.trim();
  return /^#([0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/i.test(value) || /^[a-z]{3,20}$/i.test(value)
    ? value
    : null;
}

/** Text sizes of the BBCode steps `1` to `7`. */
const STEP_SCALES = [0.8, 0.9, 1, 1.2, 1.5, 2, 2.5];
const BASE_PIXELS = 14;

/** Relative text size: `50%`, a BBCode step `1`–`7`, or Unity pixels. */
function sizeScale(raw: string): number | null {
  const match = /^(\d+(?:\.\d+)?)(%|px)?$/.exec(raw.trim());
  if (!match) return null;
  const amount = Number(match[1]);
  const unit = match[2];
  let scale = amount / BASE_PIXELS;
  if (unit === "%") scale = amount / 100;
  else if (!unit && Number.isInteger(amount) && amount >= 1 && amount <= 7)
    scale = STEP_SCALES[amount - 1] ?? 1;
  return Math.min(2.5, Math.max(0.7, scale));
}

/** The text in `nodes`; blocks end with a line break. */
export function plainText(nodes: RichNode[]): string {
  return nodes
    .map((node) => {
      if (node.type === "text") return node.text;
      if (node.type === "rule") return "\n";
      const inner = plainText(node.children);
      return node.type === "heading" || node.type === "item" ? `${inner}\n` : inner;
    })
    .join("");
}

function trimTrailingText(nodes: RichNode[]): void {
  const last = nodes[nodes.length - 1];
  if (last?.type !== "text") return;
  last.text = last.text.trimEnd();
  if (last.text === "") nodes.pop();
}

function lastIndexWhere<T>(items: T[], test: (item: T) => boolean): number {
  for (let i = items.length - 1; i >= 0; i--) if (test(items[i] as T)) return i;
  return -1;
}

function isInsideLink(stack: Frame[]): boolean {
  return stack.some((frame) => frame.tag.kind === "url" || frame.tag.kind === "img");
}

/** Builds the tree as tags open and close, tolerating broken nesting. */
class Builder {
  private readonly root: Frame = {
    tag: { name: "", kind: "ignored", closing: false, value: "", length: 0 },
    children: [],
  };
  private readonly stack: Frame[] = [this.root];
  private skipNewline = false;

  get result(): RichNode[] {
    while (this.stack.length > 1) this.closeTop();
    return this.root.children;
  }

  canTake(tag: Tag): boolean {
    return tag.closing || this.stack.length <= MAX_DEPTH;
  }

  text(text: string): void {
    const chunk = this.skipNewline ? text.replace(/^\r?\n/, "") : text;
    if (chunk === "") return;
    this.skipNewline = false;
    this.append([{ type: "text", text: chunk }]);
  }

  tag(tag: Tag): void {
    this.skipNewline = false;
    if (tag.kind === "ignored") return;
    if (tag.closing) this.close(tag.name);
    else if (tag.kind === "break") this.append([{ type: "text", text: "\n" }]);
    else if (tag.kind === "rule") this.addRule();
    else if (tag.kind === "item") this.openItem(tag);
    else this.stack.push({ tag, children: [] });
  }

  private top(): Frame {
    return this.stack[this.stack.length - 1] ?? this.root;
  }

  private append(nodes: RichNode[]): void {
    for (const node of nodes) {
      const top = this.top();
      if (top.tag.kind === "list" && node.type !== "item") {
        if (node.type === "text" && node.text.trim() === "") continue;
        this.stack.push({ tag: itemTag(), children: [] });
      }
      const target = this.top().children;
      const last = target[target.length - 1];
      if (node.type === "text" && last?.type === "text") last.text += node.text;
      else target.push(node);
    }
  }

  private addRule(): void {
    this.append([{ type: "rule" }]);
    this.skipNewline = true;
  }

  private openItem(tag: Tag): void {
    const list = lastIndexWhere(this.stack, (frame) => frame.tag.kind === "list");
    if (list < 0) return this.append([{ type: "text", text: "• " }]);
    while (this.stack.length > list + 1) this.closeTop();
    this.stack.push({ tag, children: [] });
  }

  private close(name: string): void {
    const index = lastIndexWhere(this.stack, (frame) => frame.tag.name === name);
    if (index < 0) return;
    while (this.stack.length > index) this.closeTop();
  }

  private closeTop(): void {
    const frame = this.stack.pop();
    if (!frame) return;
    if (frame.tag.kind === "item" || frame.tag.kind === "heading") trimTrailingText(frame.children);
    if (["item", "heading", "list"].includes(frame.tag.kind)) this.skipNewline = true;
    this.append(this.finish(frame));
  }

  private finish({ tag, children }: Frame): RichNode[] {
    switch (tag.kind) {
      case "bold":
        return [{ type: "format", style: "bold", children }];
      case "italic":
        return [{ type: "format", style: "italic", children }];
      case "underline":
        return [{ type: "format", style: "underline", children }];
      case "strike":
        return [{ type: "format", style: "strike", children }];
      case "color": {
        const color = safeColor(tag.value);
        return color ? [{ type: "color", color, children }] : children;
      }
      case "size": {
        const scale = sizeScale(tag.value);
        return scale ? [{ type: "size", scale, children }] : children;
      }
      case "url":
      case "img":
        return this.finishLink(tag, children);
      case "list":
        return [
          { type: "list", ordered: tag.name === "olist" || /^[1aAiI]$/.test(tag.value), children },
        ];
      case "item":
        return [{ type: "item", children }];
      case "heading": {
        const level = Math.min(3, Number(tag.name.slice(1))) as 1 | 2 | 3;
        return [{ type: "heading", level, children }];
      }
      default:
        return children;
    }
  }

  /** `[url=x]text[/url]`, `[url]x[/url]` and `[img]x[/img]`; unsafe ones stay text. */
  private finishLink(tag: Tag, children: RichNode[]): RichNode[] {
    const label = plainText(children);
    const url = safeHttpUrl(tag.kind === "url" && tag.value !== "" ? tag.value : label);
    if (!url || isInsideLink(this.stack)) return children;
    return [{ type: "link", url, children }];
  }
}

function itemTag(): Tag {
  return { name: "*", kind: "item", closing: false, value: "", length: 0 };
}

const BARE_URL = /https?:\/\/[^\s<>[\]"']+/gi;

/** `url` without the punctuation that ends a sentence, or an unmatched `)`. */
function trimUrlEnd(url: string): string {
  const trimmed = url.replace(/[.,;:!?]+$/, "");
  return trimmed.endsWith(")") && !trimmed.includes("(") ? trimmed.slice(0, -1) : trimmed;
}

/** Splits `text` so that bare http(s) URLs become link nodes. */
function linkifyText(text: string): RichNode[] {
  const nodes: RichNode[] = [];
  let last = 0;
  for (const match of text.matchAll(BARE_URL)) {
    const start = match.index ?? 0;
    const found = trimUrlEnd(match[0]);
    const url = safeHttpUrl(found);
    if (!url) continue;
    if (start > last) nodes.push({ type: "text", text: text.slice(last, start) });
    nodes.push({ type: "link", url, children: [{ type: "text", text: found }] });
    last = start + found.length;
  }
  if (last < text.length) nodes.push({ type: "text", text: text.slice(last) });
  return nodes;
}

function linkify(nodes: RichNode[]): RichNode[] {
  return nodes.flatMap((node): RichNode[] => {
    if (node.type === "text") return linkifyText(node.text);
    if (node.type === "rule" || node.type === "link") return [node];
    return [{ ...node, children: linkify(node.children) }];
  });
}

/** The nodes for a description; any text is accepted, nothing throws. */
export function parseRichText(source: string): RichNode[] {
  const builder = new Builder();
  const openers = /[[<]/g;
  let pending = 0;
  for (let match = openers.exec(source); match; match = openers.exec(source)) {
    const tag = readTag(source, match.index);
    if (!tag || !builder.canTake(tag)) continue;
    builder.text(source.slice(pending, match.index));
    builder.tag(tag);
    pending = match.index + tag.length;
    openers.lastIndex = pending;
  }
  builder.text(source.slice(pending));
  return linkify(builder.result);
}

/**
 * The nodes for a description written in the game's `markup`. Plain text keeps every tag as
 * written and only links its bare URLs.
 */
export function parseDescription(source: string, markup: DescriptionMarkup): RichNode[] {
  return markup === "Plain" ? linkifyText(source) : parseRichText(source);
}
