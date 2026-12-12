import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";

import type { DescriptionMarkup } from "@/bindings";
import { Button } from "@/components/ui/button";
import { useOpenWebUrl } from "@/hooks/useModPages";
import { parseDescription, plainText, type RichNode } from "@/lib/richText";

/** Longer than this, the description starts collapsed. */
const COLLAPSE_CHARS = 300;
const COLLAPSE_LINES = 6;

function isLong(text: string): boolean {
  return text.length > COLLAPSE_CHARS || text.split("\n").length > COLLAPSE_LINES;
}

const FORMAT_CLASSES = {
  bold: "font-bold",
  italic: "italic",
  underline: "underline",
  strike: "line-through",
} as const;

const HEADING_CLASSES = { 1: "text-base", 2: "text-sm", 3: "text-xs" } as const;

function Nodes({ nodes, onOpen }: { nodes: RichNode[]; onOpen: (url: string) => void }) {
  return nodes.map((node, index) => <NodeView key={index} node={node} onOpen={onOpen} />);
}

/** One node of a description. Everything is built as React elements, never as HTML. */
function NodeView({ node, onOpen }: { node: RichNode; onOpen: (url: string) => void }) {
  if (node.type === "text") return node.text;
  if (node.type === "rule") return <hr className="my-1 border-border" />;
  const children = <Nodes nodes={node.children} onOpen={onOpen} />;
  switch (node.type) {
    case "format":
      return <span className={FORMAT_CLASSES[node.style]}>{children}</span>;
    case "color":
      return <span style={{ color: node.color }}>{children}</span>;
    case "size":
      return <span style={{ fontSize: `${node.scale}em` }}>{children}</span>;
    case "heading":
      return (
        <span className={`block font-semibold ${HEADING_CLASSES[node.level]}`}>{children}</span>
      );
    case "list": {
      const List = node.ordered ? "ol" : "ul";
      const marker = node.ordered ? "list-decimal" : "list-disc";
      return <List className={`${marker} pl-5`}>{children}</List>;
    }
    case "item":
      return <li>{children}</li>;
    case "link":
      return (
        <button
          type="button"
          role="link"
          title={node.url}
          className="inline cursor-pointer break-all text-left text-primary underline underline-offset-2"
          onClick={() => onOpen(node.url)}
        >
          {children}
        </button>
      );
  }
}

type ModDescriptionProps = {
  text: string;
  /** How the game marks up its descriptions: only that is turned into formatting. */
  markup: DescriptionMarkup;
};

/** Mod description with its formatting and links, collapsed behind "Show more" when long. */
export function ModDescription({ text, markup }: ModDescriptionProps) {
  const { t } = useTranslation();
  const openUrl = useOpenWebUrl();
  const [expanded, setExpanded] = useState(false);
  const nodes = useMemo(() => parseDescription(text, markup), [text, markup]);
  const collapsible = useMemo(() => isLong(plainText(nodes)), [nodes]);
  return (
    <section aria-label={t("mods.description.label")} className="flex flex-col items-start gap-1">
      <div
        data-testid="mod-description"
        className={`w-full text-xs whitespace-pre-wrap break-words ${collapsible && !expanded ? "line-clamp-6" : ""}`}
      >
        <Nodes nodes={nodes} onOpen={openUrl} />
      </div>
      {collapsible && (
        <Button variant="link" size="xs" className="px-0" onClick={() => setExpanded(!expanded)}>
          {expanded ? t("mods.description.showLess") : t("mods.description.showMore")}
        </Button>
      )}
    </section>
  );
}
