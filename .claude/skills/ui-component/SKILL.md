---
name: ui-component
description: Add or compose a frontend component with shadcn/ui and Tailwind following Oxisort's conventions — theme tokens, dark mode, keyboard access, virtualized mod lists. Use for requests like "add a context menu for mods", "create the settings dialog", or "build the mod list view".
---

# UI component

## Steps

1. **Base component:** check if shadcn/ui already provides it (button,
   dialog, context-menu, dropdown-menu, tooltip, tabs, data-table…). If so,
   add it with `bunx shadcn add <component>` — ask before adding a new one.
2. **Compose** the app component in `ui/src/components/<area>/`. Never put app
   logic inside `ui/src/components/ui/` (generated shadcn files); edit those
   only for styling.
3. **Styling:** Tailwind classes using the theme's CSS variables
   (`bg-background`, `text-muted-foreground`…). No hardcoded colors.
4. **Check:** light and dark mode, keyboard navigation, visible focus.
5. **Mod lists:** virtualize with `react-virtuoso`. Never render thousands of
   mods at once. Drag & drop with `@dnd-kit/core`.

## Rules

- Functional components, named exports, no `any`.
- Icons from `lucide-react`; notifications with `sonner`.
- Data comes from hooks (see the `tauri-command` skill); components don't
  call `invoke` directly.
- Components receive `gameId` where relevant. Never assume RimWorld in UI
  text or logic.
- Components under 40 lines where possible; split large views into parts.

## Verify

Run the `check` skill.

## Output

The component, where it's used, and which shadcn components were added.
