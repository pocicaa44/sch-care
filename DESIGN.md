# SCH Care — UI/UX Design System

> **Design direction:** Modern Institutional  
> **Principles:** Elegant, calm, readable, functional, accessible, and consistent.  
> **Scope:** Student and administrator interfaces; desktop, tablet, and mobile; light and dark appearance.

This document is the source of truth for UI/UX decisions in SCH Care. Follow it when creating or modifying any user interface. Do not introduce a competing visual language without an explicit product decision.

---

## 1. Design Direction

SCH Care should feel like a polished, modern institutional product—not a generic AI-generated dashboard.

### Visual principles

- Use clear hierarchy, restrained color, and purposeful whitespace.
- Prioritize information density without making screens feel crowded.
- Prefer simple, functional layouts over decorative compositions.
- Use consistent spacing, typography, borders, and interaction states.
- Keep student and administrator experiences visually distinct while sharing the same component system.
- Design for real workflows and content, not placeholder statistics or decorative widgets.

### Inspiration (principles, not templates)

- Linear: consistency and restrained interface design.
- Vercel Dashboard: clarity and compact operational layouts.
- Notion: readable content hierarchy.
- Stripe Dashboard: structured data presentation.

Do not copy these products literally.

## 2. Brand Themes

SCH Care has two role-based visual themes.

### Student theme

**Character:** approachable, calm, supportive.

| Token | Light value |
|---|---|
| `--color-primary` | `#2563EB` |
| `--color-primary-hover` | `#1D4ED8` |
| `--color-background` | `#F8FAFC` |
| `--color-surface` | `#FFFFFF` |
| `--color-text-primary` | `#172033` |
| `--color-text-secondary` | `#64748B` |
| `--color-border` | `#E2E8F0` |
| `--color-success` | `#16A34A` |
| `--color-warning` | `#D97706` |
| `--color-danger` | `#DC2626` |

### Administrator theme

**Character:** professional, authoritative, operationally focused.

| Token | Light value |
|---|---|
| `--color-primary` | `#0F766E` |
| `--color-primary-hover` | `#115E59` |
| `--color-background` | `#F8FAFC` |
| `--color-surface` | `#FFFFFF` |
| `--color-text-primary` | `#172033` |
| `--color-text-secondary` | `#64748B` |
| `--color-border` | `#E2E8F0` |
| `--color-success` | `#16A34A` |
| `--color-warning` | `#D97706` |
| `--color-danger` | `#DC2626` |

Role themes must be implemented through semantic design tokens, not scattered hard-coded colors. Keep semantic status colors consistent across roles unless accessibility testing demonstrates a need for adjustment.

## 3. Appearance Modes

Support both light and dark modes for both roles.

### Dark mode foundation

| Token | Dark value |
|---|---|
| `--color-background` | `#0B1120` |
| `--color-surface` | `#111827` |
| `--color-surface-elevated` | `#1E293B` |
| `--color-text-primary` | `#F1F5F9` |
| `--color-text-secondary` | `#94A3B8` |
| `--color-border` | `#273449` |

Retain each role's primary identity in dark mode, adjusting shades only as needed to maintain sufficient contrast.

### Required combinations

| Role | Appearance |
|---|---|
| Student | Light |
| Student | Dark |
| Administrator | Light |
| Administrator | Dark |

### Theme behavior

- Allow Light, Dark, and System appearance preferences.
- Persist the user's appearance preference.
- Apply the role theme based on the authenticated role.
- Avoid a flash of the wrong theme during initial page load where the application architecture allows it.
- Theme selection is a presentation concern; it must never grant or imply authorization.
- Enforce permissions on the server/API, not through UI visibility alone.

## 4. Typography

Use **Inter** as the primary typeface, with a robust system sans-serif fallback.

| Usage | Size | Weight |
|---|---:|---:|
| Page heading | 24–28px | 600–700 |
| Section heading | 18–20px | 600 |
| Card heading | 15–16px | 600 |
| Body | 14px | 400 |
| Secondary text | 13px | 400–500 |
| Caption | 12px | 400–500 |

Guidelines:

- Use line heights that support comfortable reading.
- Use weight and spacing—not excessive font-size variation—to establish hierarchy.
- Avoid long lines of text in dense content areas.
- Do not use very small text for essential information.
- Use tabular numerals for aligned numeric data where supported.

## 5. Layout System

### Desktop

Use a persistent sidebar navigation layout.

| Element | Guideline |
|---|---:|
| Expanded sidebar | 240px |
| Collapsed sidebar | 72px |
| Header | 64px |
| Main content padding | 28–32px |

The main content area should use the remaining available width. Keep page titles, primary actions, filters, and content aligned consistently.

### Mobile and tablet

- Replace the desktop sidebar with a drawer or an appropriate compact navigation pattern.
- Use a compact header with clear page context.
- Use bottom navigation only when the primary navigation is small and benefits from persistent access.
- Stack forms into one column.
- Make complex tables horizontally scrollable or transform them into readable responsive layouts.
- Prevent accidental horizontal page overflow.
- Keep important actions reachable without requiring precise pointer interaction.

### Responsive breakpoints

Use these as starting points; adapt when content requires it.

| Breakpoint | Target |
|---|---|
| 640px | Small mobile |
| 768px | Tablet |
| 1024px | Small desktop |
| 1280px | Desktop |
| 1536px | Large desktop |

Do not design only for the listed widths. Test intermediate widths and real content.

## 6. Spacing, Shape, and Elevation

Use a consistent spacing scale based on 4px:

`4, 8, 12, 16, 20, 24, 32, 40, 48, 64px`

### Border radius

| Component | Radius |
|---|---:|
| Button | 8px |
| Input | 8px |
| Card | 10px |
| Dialog | 12px |
| Badge | 6px |

Use subtle borders to define surfaces. Shadows should be rare and functional, primarily to communicate elevation for overlays such as menus and dialogs. Avoid nested cards when spacing and section dividers communicate structure more clearly.

## 7. Component Guidelines

| Component | Requirements |
|---|---|
| Button | Solid, outline, and ghost variants; clear hierarchy; visible disabled and loading states |
| Input | Persistent label, clear focus state, useful validation and error text |
| Select | Consistent sizing and keyboard-accessible interaction |
| Card | Flat surface, subtle border, purposeful content grouping |
| Table | Clear column hierarchy, readable density, row actions, responsive behavior |
| Badge | Compact semantic status indicator; do not rely on color alone |
| Dialog | Clear title and actions; keyboard accessible; appropriate mobile sizing |
| Dropdown | Consistent alignment, clear active state, keyboard support |
| Sidebar | Grouped navigation, clear active item, accessible collapsed state |
| Tabs | Simple underline or restrained selected-state treatment |
| Toast | Compact, non-blocking, readable notification |
| Skeleton | Match the dimensions and shape of the content being loaded |
| Empty state | Explain what is absent and provide a relevant next action when available |

Use a consistent icon set already present in the project. Do not mix unrelated icon styles. Icons must not replace labels where the meaning would be unclear.

## 8. Dashboard Information Architecture

### Student dashboard

Prioritize information that helps students understand their status and take the next action.

Recommended order:

1. Greeting and student identity/context.
2. Current service or report status.
3. Recent activity and updates.
4. Important announcements or information.
5. Relevant history and supporting details.

Do not fill the student dashboard with operational metrics intended for administrators.

### Administrator dashboard

Prioritize operational awareness and actionable work.

Recommended order:

1. Operational summary metrics that support real decisions.
2. Pending items or reports requiring action.
3. Recent activity.
4. Trends or charts when they provide meaningful insight.
5. Useful distribution or breakdowns.

Every metric and chart must answer a real operational question. Avoid decorative charts, redundant statistics, and meaningless KPI cards.

## 9. Interaction and Feedback

- Use restrained transitions, typically 150–200ms.
- Provide visible hover, focus, active, disabled, and loading states.
- Ensure keyboard navigation and logical focus order.
- Use skeletons for loading content when layout stability benefits from them.
- Make empty states informative rather than merely displaying “No data”.
- Explain errors in specific, actionable language.
- Confirm destructive actions and clearly identify their consequences.
- Validate forms close to the relevant fields and provide a useful summary when appropriate.
- Preserve user input when recoverable errors occur.
- Respect reduced-motion preferences.
- Avoid animations that delay routine work or distract from content.

## 10. Accessibility

Target WCAG 2.2 AA where practical.

- Maintain sufficient text and UI contrast in both appearance modes.
- Never communicate status through color alone; pair color with text, iconography, or another cue.
- Ensure interactive controls have accessible names.
- Support keyboard operation and visible focus indicators.
- Associate form labels, hints, and errors programmatically.
- Use semantic HTML elements and correct heading order.
- Provide touch targets of at least 44 × 44px where practical.
- Ensure dialogs manage focus correctly.
- Test zoom and reflow at narrow viewport widths.

## 11. Strictly Avoid

The following patterns are prohibited unless a specific product requirement explicitly justifies an exception:

- Gradients of any kind.
- Glassmorphism and translucent decorative panels.
- Neon or oversaturated decorative colors.
- Excessive shadows or rounded corners.
- Animated or decorative background effects.
- Floating blobs and random ornamental elements.
- Emoji used as interface icons.
- Excessive card nesting.
- Decorative statistics or charts without a clear purpose.
- Arbitrary colors that bypass semantic tokens.
- Inconsistent icon families or typography.
- Desktop-only layouts.
- Low-contrast text and placeholder-only form labels.
- UI elements that look interactive but do nothing.

## 12. Implementation Guidance

Implement the design system using the project's existing framework and styling conventions. Do not introduce a new UI library or dependency solely to match this document without first checking the existing stack and explaining why the dependency is necessary.

Recommended conceptual organization (adapt to the actual project structure):

```text
src/
└── styles/
    ├── tokens.css
    ├── themes/
    │   ├── student.css
    │   └── admin.css
    ├── light.css
    ├── dark.css
    └── global.css
```

Implementation principles:

- Define semantic CSS variables/design tokens for color, typography, spacing, radius, borders, and elevation.
- Keep role theme selection separate from light/dark appearance selection.
- Build reusable components instead of duplicating styles across pages.
- Prefer existing project dependencies and components where suitable.
- Keep styling responsive and avoid unnecessary client-side complexity.
- Do not hard-code role-specific colors throughout component styles.
- Ensure every theme combination is tested, including forms, tables, dialogs, charts, and overlays.

## 13. Definition of Done for UI Work

A UI change is complete only when:

- It follows this document and the existing product requirements.
- It works for the relevant student and/or administrator role.
- It is usable in light and dark modes.
- It is responsive at mobile, tablet, and desktop widths.
- It has appropriate loading, empty, error, disabled, and success states where relevant.
- Keyboard interaction and visible focus states work.
- Text and controls have adequate contrast.
- No unintended horizontal overflow or layout breakage is present.
- Existing application behavior and authorization rules remain intact.
- No unnecessary dependencies or decorative UI have been introduced.

---

**Final design decision:** SCH Care uses one shared, accessible design system with two role-based visual identities (Student and Administrator) and two appearance modes (Light and Dark). Prioritize usability, accessibility, consistency, and operational clarity over visual novelty.
