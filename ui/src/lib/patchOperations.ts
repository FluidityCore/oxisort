/** What a patch operation does to the node its path selects. */
export type OperationKind = "replace" | "add" | "remove" | "attributeSet";

export const OPERATION_KINDS: OperationKind[] = ["replace", "add", "remove", "attributeSet"];

/** One step from a definition down to the chosen node: its tag and, for list items, its position. */
export type NodeStep = { tag: string; index?: number };

/** The `<xpath>` texts of a patch's operations, in order. */
export function operationPaths(operations: string): string[] {
  return [...operations.matchAll(/<xpath>([\s\S]*?)<\/xpath>/g)]
    .map((match) => unescapeXml(match[1] ?? "").trim())
    .filter((path) => path.length > 0);
}

/**
 * The path from the game's definitions to a node of one definition: the definition is picked by
 * its name, and list items (`li`) by their position, since they have no name of their own.
 */
export function definitionPath(
  kind: string,
  name: string,
  steps: NodeStep[],
  byAttribute = false,
): string {
  const condition = byAttribute ? `@Name=${quote(name)}` : `defName=${quote(name)}`;
  const tail = steps.map((step) => (step.index ? `${step.tag}[${step.index}]` : step.tag));
  return [`Defs/${kind}[${condition}]`, ...tail].join("/");
}

/** One `<li Class="PatchOperation…">` item for `kind`, ready to append to a patch. */
export function buildOperation(
  kind: OperationKind,
  path: string,
  value: string,
  attribute = "",
): string {
  const xpath = `  <xpath>${escapeXml(path)}</xpath>`;
  switch (kind) {
    case "remove":
      return [`<li Class="PatchOperationRemove">`, xpath, "</li>"].join("\n");
    case "attributeSet":
      return [
        `<li Class="PatchOperationAttributeSet">`,
        xpath,
        `  <attribute>${escapeXml(attribute)}</attribute>`,
        `  <value>${escapeXml(value)}</value>`,
        "</li>",
      ].join("\n");
    default: {
      const className = kind === "replace" ? "PatchOperationReplace" : "PatchOperationAdd";
      return [`<li Class="${className}">`, xpath, `  <value>${value}</value>`, "</li>"].join("\n");
    }
  }
}

/** Appends an operation to a patch's operations, separated by a blank line. */
export function appendOperation(operations: string, operation: string): string {
  const current = operations.trimEnd();
  return current ? `${current}\n\n${operation}` : operation;
}

function quote(text: string): string {
  return text.includes('"') ? `'${text}'` : `"${text}"`;
}

function escapeXml(text: string): string {
  return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

function unescapeXml(text: string): string {
  return text
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&amp;/g, "&");
}
