import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";

import type { DefEntry } from "@/bindings";
import type { Patches } from "@/hooks/usePatches";
import { definitionPath, type NodeStep } from "@/lib/patchOperations";
import { cn } from "@/lib/utils";

/** The node the user clicked: its path into the definitions and its XML, to prefill a value. */
export type ChosenNode = { path: string; xml: string; tag: string };

type DefTreeProps = {
  patches: Patches;
  modId: string;
  def: DefEntry;
  chosen: ChosenNode | null;
  onChoose: (node: ChosenNode) => void;
};

/** The definition's XML as a tree; clicking a node chooses it and works out its XPath. */
export function DefTree({ patches, modId, def, chosen, onChoose }: DefTreeProps) {
  const { t } = useTranslation();
  const [root, setRoot] = useState<Element | null>(null);
  useEffect(() => {
    void patches.def(modId, def.kind, def.name).then((xml) => setRoot(xml ? parse(xml) : null));
    // The tree depends on the definition only; `patches` changes on every refresh.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [modId, def.kind, def.name]);
  if (!root) return <p className="text-sm text-muted-foreground">{t("patches.loading")}</p>;
  const byAttribute = !root.querySelector(":scope > defName");
  const choose = (element: Element, steps: NodeStep[]) =>
    onChoose({
      path: definitionPath(def.kind, def.name, steps, byAttribute),
      xml: new XMLSerializer().serializeToString(element),
      tag: element.tagName,
    });
  return (
    <div className="flex flex-col gap-1">
      <p className="text-sm">{t("patches.chooseNode")}</p>
      <div
        className="max-h-80 overflow-auto rounded-md border p-2 font-mono text-xs"
        data-testid="patch-def-tree"
      >
        <TreeNode
          element={root}
          steps={[]}
          chosenPath={chosen?.path ?? null}
          pathOf={(steps) => definitionPath(def.kind, def.name, steps, byAttribute)}
          onChoose={choose}
        />
      </div>
    </div>
  );
}

type TreeNodeProps = {
  element: Element;
  steps: NodeStep[];
  chosenPath: string | null;
  pathOf: (steps: NodeStep[]) => string;
  onChoose: (element: Element, steps: NodeStep[]) => void;
};

function TreeNode({ element, steps, chosenPath, pathOf, onChoose }: TreeNodeProps) {
  const children = [...element.children];
  const text = children.length === 0 ? element.textContent?.trim() : "";
  return (
    <div className={steps.length > 0 ? "pl-4" : ""}>
      <button
        type="button"
        onClick={() => onChoose(element, steps)}
        className={cn(
          "rounded px-1 text-left outline-none hover:bg-muted focus-visible:ring-2 focus-visible:ring-ring",
          chosenPath === pathOf(steps) && "bg-primary/15 text-foreground",
        )}
      >
        <span className="text-primary">&lt;{element.tagName}</span>
        {[...element.attributes].map((attribute) => (
          <span key={attribute.name} className="text-muted-foreground">
            {" "}
            {attribute.name}="{attribute.value}"
          </span>
        ))}
        <span className="text-primary">&gt;</span>
        {text && <span>{text}</span>}
      </button>
      {children.map((child, index) => (
        <TreeNode
          key={index}
          element={child}
          steps={[...steps, stepOf(child, children)]}
          chosenPath={chosenPath}
          pathOf={pathOf}
          onChoose={onChoose}
        />
      ))}
    </div>
  );
}

/** A child's step: list items (and repeated tags) carry their position among same-tag siblings. */
function stepOf(child: Element, siblings: Element[]): NodeStep {
  const same = siblings.filter((sibling) => sibling.tagName === child.tagName);
  if (same.length === 1 && child.tagName !== "li") return { tag: child.tagName };
  return { tag: child.tagName, index: same.indexOf(child) + 1 };
}

function parse(xml: string): Element | null {
  const doc = new DOMParser().parseFromString(xml, "application/xml");
  return doc.querySelector("parsererror") ? null : doc.documentElement;
}
