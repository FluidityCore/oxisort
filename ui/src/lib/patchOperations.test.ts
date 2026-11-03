import { expect, test } from "@playwright/test";

import { appendOperation, buildOperation, definitionPath, operationPaths } from "./patchOperations";

test("the paths of a patch are read from its xpath elements", () => {
  const operations = `<li Class="PatchOperationReplace">
  <xpath>Defs/ThingDef[defName="A"]/statBases/Mass</xpath>
</li>
<li Class="PatchOperationRemove"><xpath> Defs/ThingDef[defName="B"]/comps/li[2] </xpath></li>`;
  expect(operationPaths(operations)).toEqual([
    'Defs/ThingDef[defName="A"]/statBases/Mass',
    'Defs/ThingDef[defName="B"]/comps/li[2]',
  ]);
});

test("a node path picks the definition by name and list items by position", () => {
  const steps = [{ tag: "statBases" }, { tag: "MarketValue" }];
  expect(definitionPath("ThingDef", "Gun_Revolver", steps)).toBe(
    'Defs/ThingDef[defName="Gun_Revolver"]/statBases/MarketValue',
  );
  expect(
    definitionPath("ThingDef", "BaseGun", [{ tag: "comps" }, { tag: "li", index: 2 }], true),
  ).toBe('Defs/ThingDef[@Name="BaseGun"]/comps/li[2]');
});

test("each kind of operation is a PatchOperation item with its fields", () => {
  const path = 'Defs/ThingDef[defName="A"]/statBases';
  expect(buildOperation("replace", `${path}/Mass`, "<Mass>2</Mass>")).toContain(
    '<li Class="PatchOperationReplace">\n  <xpath>Defs/ThingDef[defName="A"]/statBases/Mass</xpath>\n  <value><Mass>2</Mass></value>',
  );
  expect(buildOperation("add", path, "<Beauty>1</Beauty>")).toContain("PatchOperationAdd");
  expect(buildOperation("remove", path, "")).not.toContain("<value>");
  expect(buildOperation("attributeSet", path, "True", "Abstract")).toContain(
    "<attribute>Abstract</attribute>\n  <value>True</value>",
  );
});

test("operations are appended after a blank line", () => {
  expect(appendOperation("", "<li/>")).toBe("<li/>");
  expect(appendOperation("<a/>\n\n", "<li/>")).toBe("<a/>\n\n<li/>");
});
