# Reference: the theme and the logo

The look of Sidekicks lives in `crates/sidekicks-ui/src/theme/`; the code's documentation is `cargo doc -p sidekicks-ui --open`. Everything inside a `SidekicksTheme` gets Sidekicks' colours through the zgui-ui tokens (`--zui-*`).

## `ui.theme`

| Value | Scheme |
| --- | --- |
| `light` | always light |
| `dark` | always dark |
| `system`, or any other value | the desktop's appearance (on macOS, read when the window opens: ADR 0002) |

## Colours

| Role | Light | Dark | zgui-ui tokens |
| --- | --- | --- | --- |
| background | `#f6f6f7` | `#18191d` | `background` |
| panel | `#ffffff` | `#1f2025` | `card`, `popover`, `sidebar` |
| panel 2 | `#f0f1f3` | `#26282e` | `secondary`, `muted`, `accent`, `sidebar-accent` |
| border | `#e2e3e6` | `#2f3138` | `border` |
| divider | `#c8cad0` | `#464a53` | `input`, `sidebar-border` |
| text | `#1d1f24` | `#e6e7eb` | `foreground` and every `*-foreground` of a surface |
| muted text | `#686c77` | `#8b8f9a` | `muted-foreground` |
| accent | `#3667d0` | `#7aa2f7` | `primary`, `ring`, `sidebar-primary`, `sidebar-ring` |
| on accent | `#ffffff` | `#18191d` | `primary-foreground`, `sidebar-primary-foreground` |
| danger | `#c9354f` | `#f7768e` | `destructive`, `danger` |
| ok | `#317b3f` | `#9ece6a` | `success` |
| warning | `#906313` | `#e0af68` | `warning` |
| on a tone | `#ffffff` | `#18191d` | `destructive-`, `success-`, `warning-foreground` |
| code background | `#f4f5f7` | `#15161a` | (Sidekicks' own) |

The corner radius base is `8px` (`--zui-radius-base`); spacing, typography, shadows and motion keep the zgui-ui values.

## Contrast rules (checked by `cargo test -p sidekicks-ui`)

| Check | Minimum (WCAG AA) |
| --- | --- |
| text, muted text, accent, danger, ok and warning on background, panel and panel 2 | 4.5:1 |
| the text of each filled control on its fill | 4.5:1 |
| the focus ring on background, panel and panel 2 | 3:1 |

## Logo and icons

The logo is **Orbite**: you in the centre, your agents in orbit around you.

| File in `crates/sidekicks-ui/assets/` | Use |
| --- | --- |
| `logo/sidekicks-mark.svg` | the mark on a light ground |
| `logo/sidekicks-mark-dark.svg` | the mark on a dark ground |
| `logo/sidekicks-favicon.svg` | 16–32 px, without the orbit |
| `logo/sidekicks-app-icon.svg`, `icons/appicon.svg` | the application icon (source of the images below) |
| `icons/appicon.png` | 1024 × 1024 |
| `icons/icons.icns`, `icons/appicon.icon/` | macOS |
| `icons/icon.ico` | Windows (after 1.0.0) |

| Logo colour | Light ground | Dark ground |
| --- | --- | --- |
| ring | `#c9cce8` | `#4a5078` |
| centre | `#1e2240` | `#ffffff` |
| teal | `#12a39a` | `#2fd1c5` |
| coral | `#ff7a59` | `#ff7a59` |
