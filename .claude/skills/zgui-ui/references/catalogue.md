# Component catalogue

Use this file to select a module. Confirm names and props in `crates/zgui-ui/src/prelude.rs` and the module source at the active revision.

## Atoms and content

| Module | Components |
|---|---|
| `button` | `Button` |
| `button_group` | `ButtonGroup`, separator, text |
| `badge` | `Badge` |
| `label` | `Label` |
| `kbd` | `Kbd`, `KbdGroup` |
| `separator` | `Separator` |
| `skeleton` | `Skeleton` |
| `spinner` | `Spinner` |
| `avatar` | `Avatar`, image, fallback, badge, group |
| `aspect_ratio` | `AspectRatio` |
| `alert` | `Alert`, title, description |
| `card` | `Card`, header, title, description, content, action, footer |
| `empty` | `Empty`, header, media, title, description, content |
| `item` | `Item`, group, media, header, content, title, description, actions, footer, separator |
| `progress` | `Progress` |

## Forms and values

| Module | Components |
|---|---|
| `input` | `Input` |
| `textarea` | `Textarea` |
| `input_group` | group, addon, button, input, text, textarea |
| `input_otp` | `InputOtp`, group, separator |
| `field` | field, set, legend, group, label, title, content, description, error, separator |
| `form` | form, field, item, label, description, message, submit |
| `native_select` | select, option group, option |
| `checkbox` | `Checkbox`, tri-state `Checked` |
| `radio_group` | group, item |
| `switch` | `Switch` |
| `toggle` | `Toggle` |
| `toggle_group` | group, item |
| `slider` | `Slider` |
| `calendar` | `Calendar`, day, date/range/locale types |
| `date_picker` | `DatePicker` |

## Disclosure and navigation

| Module | Components |
|---|---|
| `collapsible` | root, trigger, content |
| `accordion` | root, item, trigger, content |
| `tabs` | root, list, trigger, content |
| `menubar` | root, menu, trigger, content, items, groups, radio/checkbox items, separators, shortcuts |
| `navigation_menu` | root, list, item, trigger, content, link, indicator |
| `breadcrumb` | root, list, item, link, page, separator, ellipsis |
| `pagination` | root, content, item, link, previous, next, ellipsis |
| `sidebar` | provider, panel, rail, inset, bands, groups, menus, actions, badges, skeletons, trigger |
| `settings` | root, page list, page, pane, group, label, description, item |

## Layout, scrolling, and data

| Module | Components |
|---|---|
| `scroll_area` | `ScrollArea`, `ScrollBar` |
| `resizable` | panel group, panel, handle |
| `carousel` | root, content, item, previous, next |
| `table` | table, caption, header, body, footer, row, head, cell |
| `data_table` | `DataTable`, `Column`, `DataModel`, resizer and model types |
| `virtualize` | `VirtualList`, virtual-window types |
| `chart` | `Chart`, container, tooltip, legend, series/plot/scale types |

Use `Table` for presentational table structure. Use `DataTable` for model-driven sorting, filtering, paging, selection, resizing, or virtualization. Use `VirtualList` for a uniform large list.

## Modal and anchored surfaces

| Module | Components |
|---|---|
| `dialog` | root, trigger, content, header, title, description, footer, close, dismiss |
| `alert_dialog` | root, trigger, content, media, title, description, footer, action, cancel |
| `sheet` | root, trigger, content, header, title, description, footer, close, dismiss |
| `drawer` | root, trigger, content, handle, header, title, description, footer, close |
| `popover` | root, trigger, content, header, title, description, close |
| `tooltip` | provider, root, trigger, content, arrow |
| `hover_card` | root, trigger, content |
| `toast` | `Toaster`, queue, toast, item, action |

Use an alert dialog for a modal decision that must receive an explicit answer. Check dismissal props on each surface; protocols intentionally differ.

## Menus and selection surfaces

| Module | Components |
|---|---|
| `menu` | item, checkbox item, radio group/item, group, label, separator, shortcut, submenu parts |
| `dropdown_menu` | root, trigger, content; compose menu items inside |
| `context_menu` | root, trigger, content; compose menu items inside |
| `select` | root, trigger, value, content, group, label, item, separator |
| `combobox` | root, input, content, group, label, item, separator, empty |
| `command` | root, dialog, input, list, group, item, separator, shortcut, empty |

Choose by interaction contract:

- Menu: invoke an action.
- Select: choose one value from a fixed list.
- Combobox: filter and choose a value by typing.
- Command: search and invoke commands.
- Context menu: invoke actions at a pointer target.

## Public support modules

These modules can be outside the prelude:

| Module | Use |
|---|---|
| `overlay` | Build a new modal or anchored surface protocol |
| `listbox` | Build a new registered selection surface |
| `support` | Shared press, editing, value, and variant helpers |

Headless equivalents live in `zgui-ui-primitives`:

- `state`: `Binding`, controlled/uncontrolled state.
- `collection`: ordered item registration.
- `focus`: focus scopes and containment.
- `dismiss`: layered outside-interaction dismissal.
- `popper`: anchored placement.
- `presence`: mount lifetime through exit completion.
- `diag`: diagnostic clock and switches.

Inspect `zgui-ui-primitives/src/prelude.rs` for current exports.
