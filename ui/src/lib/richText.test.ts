import { expect, test } from "@playwright/test";

import { parseDescription, parseRichText, plainText, type RichNode, safeHttpUrl } from "./richText";

const text = (value: string): RichNode => ({ type: "text", text: value });

/** Every `link` node in the tree. */
function links(nodes: RichNode[]): string[] {
  return nodes.flatMap((node) => {
    if (node.type === "link") return [node.url];
    return node.type === "text" || node.type === "rule" ? [] : links(node.children);
  });
}

test("Unity rich text becomes typed formatting nodes", () => {
  const nodes = parseRichText("<b>Bold</b> <i>it</i> <u>under</u> <color=#ff0000>red</color>");
  expect(nodes).toEqual([
    { type: "format", style: "bold", children: [text("Bold")] },
    text(" "),
    { type: "format", style: "italic", children: [text("it")] },
    text(" "),
    { type: "format", style: "underline", children: [text("under")] },
    text(" "),
    { type: "color", color: "#ff0000", children: [text("red")] },
  ]);
});

test("color names, quoted values and sizes are understood", () => {
  expect(parseRichText('<color="red">r</color>')).toEqual([
    { type: "color", color: "red", children: [text("r")] },
  ]);
  expect(parseRichText("<size=28>big</size>")).toEqual([
    { type: "size", scale: 2, children: [text("big")] },
  ]);
  expect(parseRichText("[size=5]five[/size]")).toEqual([
    { type: "size", scale: 1.5, children: [text("five")] },
  ]);
  expect(parseRichText("<size=150%>x</size>")).toEqual([
    { type: "size", scale: 1.5, children: [text("x")] },
  ]);
});

test("an invalid color or size keeps the text without styling", () => {
  expect(parseRichText("<color=url(x)>a</color><size=big>b</size>")).toEqual([text("ab")]);
  expect(parseRichText("[color=red;background:url(x)]a[/color]")).toEqual([text("a")]);
});

test("BBCode formatting, headings and rules", () => {
  const nodes = parseRichText("[h1]Title[/h1]\nBody [b]bold[/b] [strike]gone[/strike][hr]\nEnd");
  expect(nodes).toEqual([
    { type: "heading", level: 1, children: [text("Title")] },
    text("Body "),
    { type: "format", style: "bold", children: [text("bold")] },
    text(" "),
    { type: "format", style: "strike", children: [text("gone")] },
    { type: "rule" },
    text("End"),
  ]);
});

test("deeper headings share the smallest size", () => {
  expect(parseRichText("[h6]x[/h6]")).toEqual([
    { type: "heading", level: 3, children: [text("x")] },
  ]);
});

test("lists group their items and ignore the whitespace between them", () => {
  const nodes = parseRichText("Intro\n[list]\n[*]One\n[*]Two [b]b[/b]\n[/list]\nOutro");
  expect(nodes).toEqual([
    text("Intro\n"),
    {
      type: "list",
      ordered: false,
      children: [
        { type: "item", children: [text("One")] },
        {
          type: "item",
          children: [text("Two "), { type: "format", style: "bold", children: [text("b")] }],
        },
      ],
    },
    text("Outro"),
  ]);
  expect(parseRichText("[olist][*]a[/olist]")).toEqual([
    { type: "list", ordered: true, children: [{ type: "item", children: [text("a")] }] },
  ]);
});

test("an item outside a list is a bullet and text before the first item still shows", () => {
  expect(parseRichText("[*]alone")).toEqual([text("• alone")]);
  expect(plainText(parseRichText("[list]loose[*]item[/list]"))).toBe("loose\nitem\n");
});

test("[url] tags make links, with or without a label", () => {
  const nodes = parseRichText("[url=https://a.test/x?y=1]label[/url] [url]https://b.test[/url]");
  expect(nodes).toEqual([
    { type: "link", url: "https://a.test/x?y=1", children: [text("label")] },
    text(" "),
    { type: "link", url: "https://b.test/", children: [text("https://b.test")] },
  ]);
});

test("[img] becomes a link instead of a remote image", () => {
  const nodes = parseRichText("[img]https://a.test/pic.png[/img]");
  expect(nodes).toEqual([
    { type: "link", url: "https://a.test/pic.png", children: [text("https://a.test/pic.png")] },
  ]);
});

test("bare URLs become links without their trailing punctuation", () => {
  const nodes = parseRichText(
    "See https://a.test/page, or (http://b.test/x). Also https://c.test/(y)!",
  );
  expect(links(nodes)).toEqual(["https://a.test/page", "http://b.test/x", "https://c.test/(y)"]);
  expect(plainText(nodes)).toBe(
    "See https://a.test/page, or (http://b.test/x). Also https://c.test/(y)!",
  );
});

test("a URL inside a link is not linked twice", () => {
  const nodes = parseRichText("[url=https://a.test]https://b.test[/url]");
  expect(links(nodes)).toEqual(["https://a.test/"]);
  expect(parseRichText("[url=https://a.test][url=https://b.test]x[/url][/url]")).toEqual([
    {
      type: "link",
      url: "https://a.test/",
      children: [{ type: "text", text: "x" }],
    },
  ]);
});

test("broken nesting closes what is open and drops stray closing tags", () => {
  expect(parseRichText("[b][i]x[/b]y[/i]")).toEqual([
    {
      type: "format",
      style: "bold",
      children: [{ type: "format", style: "italic", children: [text("x")] }],
    },
    text("y"),
  ]);
  expect(parseRichText("a</b>[/url]b")).toEqual([text("ab")]);
  expect(parseRichText("<b>never closed")).toEqual([
    { type: "format", style: "bold", children: [text("never closed")] },
  ]);
});

test("mixed rich text and BBCode keep each tag's own meaning", () => {
  const nodes = parseRichText("<b>[i]both[/i]</b>");
  expect(nodes).toEqual([
    {
      type: "format",
      style: "bold",
      children: [{ type: "format", style: "italic", children: [text("both")] }],
    },
  ]);
});

test("brackets and comparisons that are not tags stay as written", () => {
  const source = "[1.5] [WIP] 1 < 2 > 0, [b unclosed and <3 [/";
  expect(plainText(parseRichText(source))).toBe(source);
});

test("tags that are known but have no formatting only lose the tag", () => {
  expect(plainText(parseRichText("[quote]q[/quote][center]c[/center]a<br>b"))).toBe("qca\nb");
});

test("javascript:, data: and other schemes never become links", () => {
  const source = [
    "[url=javascript:alert(1)]a[/url]",
    "[url]javascript:alert(2)[/url]",
    "[url=data:text/html,<b>x</b>]b[/url]",
    "[url=file:///C:/Windows/notepad.exe]c[/url]",
    "[url=steam://run/294100]d[/url]",
    "[url=//evil.test]e[/url]",
    "[url=ja\tvascript:alert(3)]f[/url]",
    "[img]javascript:alert(4)[/img]",
    "[img]data:image/png;base64,AAAA[/img]",
    "javascript:alert(5)",
  ].join(" ");
  expect(links(parseRichText(source))).toEqual([]);
  expect(plainText(parseRichText("[url=javascript:alert(1)]a[/url]"))).toBe("a");
});

test("HTML tags and attributes are text, never nodes", () => {
  const source =
    '<script>alert(1)</script><img src=x onerror=alert(1)><a href="javascript:alert(2)">x</a>';
  const nodes = parseRichText(source);
  expect(nodes).toEqual([text(source)]);
  expect(JSON.stringify(parseRichText("<iframe src=//evil.test></iframe>"))).not.toContain(
    '"type":"link"',
  );
});

test("only text and the known node types come out, whatever goes in", () => {
  const types = new Set([
    "text",
    "format",
    "color",
    "size",
    "link",
    "heading",
    "list",
    "item",
    "rule",
  ]);
  const walk = (nodes: RichNode[]): boolean =>
    nodes.every(
      (node) => types.has(node.type) && ("children" in node ? walk(node.children) : true),
    );
  const hostile = '[color=#fff onmouseover=alert(1)]<b onclick=x>[url="><script>]a[/url]';
  expect(walk(parseRichText(hostile))).toBe(true);
});

test("very deep nesting stays bounded", () => {
  const nodes = parseRichText("[b]".repeat(500) + "x" + "[/b]".repeat(500));
  let depth = 0;
  for (let node: RichNode | undefined = nodes[0]; node && "children" in node; depth++) {
    node = node.children[0];
  }
  expect(depth).toBeLessThanOrEqual(30);
  expect(plainText(nodes)).toContain("x");
});

test("a plain description keeps an unclosed [B] as text and the rest unformatted", () => {
  // A keyboard shortcut in a Project Zomboid mod.info, where BBCode means nothing.
  const source =
    "- Crafting: [B] on a recipe ingredient opens the Crafting window\n- <b>Next</b> line";
  expect(parseDescription(source, "Plain")).toEqual([text(source)]);
});

test("a plain description still links bare URLs", () => {
  const nodes = parseDescription("[I] Docs: https://a.test/x.", "Plain");
  expect(plainText(nodes)).toBe("[I] Docs: https://a.test/x.");
  expect(links(nodes)).toEqual(["https://a.test/x"]);
});

test("a description with tags is read as rich text and BBCode, as before", () => {
  const source = "<b>Bold</b> [i]it[/i] [url=https://a.test]a link[/url]\n[B] opens bold";
  expect(parseDescription(source, "Tags")).toEqual(parseRichText(source));
});

test("an empty description has no nodes", () => {
  expect(parseRichText("")).toEqual([]);
});

test("safeHttpUrl accepts only http and https", () => {
  expect(safeHttpUrl(" HTTPS://Example.test/a b ")).toBe("https://example.test/a%20b");
  expect(safeHttpUrl("http://example.test")).toBe("http://example.test/");
  expect(safeHttpUrl("javascript:alert(1)")).toBeNull();
  expect(safeHttpUrl("https:evil")).toBeNull();
  expect(safeHttpUrl("example.test")).toBeNull();
  expect(safeHttpUrl("https://")).toBeNull();
});
