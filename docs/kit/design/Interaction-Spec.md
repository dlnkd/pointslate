# Interaction details for the first build

> **Changed on 2026-12-27.** This is the design that the project started from. The program differs from it now, by dlnkd's decisions:
>
> - **The slate** (called panel here) is only its buttons. The grip, the name, the status, Edit and the handle are gone. It is dragged by any place that isn't a button, and a pull at a corner makes everything on it larger or smaller.
> - **Preview, Paused, Ready and Arm are gone.** The first press on a button asks for the keyboard. With that, the buttons always work, except while the screen is locked or a window of PointSlate's is open.
> - **The slate says nothing when a press worked.** If it didn't, a short message next to the slate says why.
> - **The tray icon** hides and shows the slate. Its menu has every slate, Edit slates and Quit. A right click on the slate opens the editing window too.
> - **One editing window** has the list of slates and the draft of the marked one. Slates have as many columns and rows as they need, and buttons can be of any width.
> - **Colors, icons, images, opacity and text color** go beyond the table of swatches, which are still the ready-made colors.
>
> What still holds: the slate never takes the keyboard, the sizes of a button at 100% (Standard) and the space of 6 between two, the ready-made colors, moving and swapping in the draft, saving and its failures, and importing. The record is [Redesign-2026-12.md](../../evidence/Redesign-2026-12.md).

The mockups show the proposed behavior of a six-button Browser panel and the editor. In the PDF, Edit goes to page 5. Cancel and Save panel return to page 4. These links navigate between drawings. They do not retain edits or send commands.

## The panel

![Browser panel with six labeled buttons and the Ready status](Panel.png)

A pointer or finger can choose a tile without activating the panel window. Only the normal editor, setup and import windows accept keyboard focus. When a desktop cannot support this behavior, show the setup window with an explanation and a local preview.

| Part | Proposed behavior |
|---|---|
| Grip | Opens a menu for screen, corner, size, collapse, pause and quit. Choosing placement cancels any pending gesture. |
| Browser | Shows the panel name. Opens the list of saved profiles. Selecting a profile pauses output. |
| Status | Shows Preview, Paused, Ready or a reason that shortcuts are unavailable. Use Arm to leave Paused. Press Ready to pause. |
| Edit | Opens the regular editor. A second click raises the same editor and keeps unsaved edits. |
| Tile | Shows an icon, label and action hint. Pressing highlights it. Releasing inside the same tile runs the action once if still eligible. |
| Handle | Restores a collapsed panel in Paused mode. A second launch reveals the handle or resets a lost position. |

### First launch

1. Show Browser in Preview and let the user test a tile before any permission request. Show the actual shortcut and what the example expects Firefox to do.
2. Explain that keyboard shortcuts go to the focused window. Use an explicit Enable shortcuts button to open desktop permission. Ask for keyboard access only. Keep Preview usable after denial.
3. Once the device is ready, dismiss setup and show Paused. Instruct the user to click the target window, then Arm. Arming never sends a shortcut.
4. Mark the panel Ready. On the first action show brief confirmation that the shortcut was sent. Do not claim that the receiving app completed it.

### Visual and touch targets

Use these as initial measurements in logical pixels. Confirm them on the lead setup before refining typography.

| Size | Tile width × height | Gap | Header height |
|---|---|---|---|
| Compact | 100 × 72 | 6 | 52 |
| Standard | 130 × 92 | 6 | 56 |
| Large | 164 × 116 | 8 | 64 |

Use a minimum hit area of 48 × 48 for each control. Give the grip and status independent space. Use 12 pixels of outer padding, round tile corners by 10 pixels and place the panel 16 pixels from the selected corner. Reserve space for the centered action hint. Let a short label wrap to a second line or use an ellipsis with the complete accessible name. At high text sizes, offer a larger panel before clipping. The mockups are scaled illustrations.

| Swatch | Background | Text |
|---|---|---|
| Mint | #9CEACD | #142334 |
| Sky | #B3D9FE | #142334 |
| Lilac | #CDC3FF | #142334 |
| Amber | #FFD28D | #142334 |
| Rose | #FFBEBC | #142334 |
| Slate | #32445C | #FFFFFF |

Use a visible outline and a pressed state, alongside text for blocked or unavailable controls. Respect reduced motion. Do not make users infer a mode from color alone.

## The editor

![Panel editor with Reopen tab selected, a label field, a shortcut and a color palette](Editor.png)

Open a draft of the active panel. Keep controls in logical keyboard order. Every edit updates a preview that cannot reach a live adapter.

- Select a tile to change label, icon, color, shortcut or width. Show the actual action even if the label differs. Keep a clear action summary for screen readers.
- Activate an empty cell to add a tile. Offer a preset or a list of allowed keys and media commands. A label alone is incomplete.
- Choose Move and then a destination. Arrow keys move the selection, Enter confirms and Escape cancels the move. Dragging follows the same validation rules. Equal widths can swap. Other occupied destinations stay unchanged.
- Wide extends a tile one cell to the right. At an edge, explain that the user must move the tile. For a conflict, name the neighbor that occupies the cell.
- Remove leaves an empty slot. Disable Save when no tiles remain. Keep undo history for this editing session. Cancel asks before discarding a changed draft.
- Save panel validates before committing. On failure, leave the draft open with retry and export options. On success, return to Paused. Refocus the target and arm again.

## Words for difficult states

| State | Suggested text | Action |
|---|---|---|
| Preview | “Try a button here. Nothing will be sent to another app.” | Enable shortcuts |
| Permission denied | “Keyboard access is off. You can still edit and preview this panel.” | Try again |
| Paused | “Choose the window you want to control, then arm the panel.” | Arm |
| Layout unavailable | “This shortcut can’t be mapped on the current keyboard layout.” | Edit button |
| Missing media player | “Open a player or choose a different one.” | Choose player |
| Output interrupted | “The shortcut may have been sent. Check the app before trying again.” | Return to setup |
| Save failed | “Your last saved panel is unchanged. This draft is still open.” | Retry or export draft |
| Import conflict | “A panel with this name already exists.” | Choose a name or cancel |

Use the save-failure wording only after confirming that the previous version is intact. If the final file state is unknown, preserve both copies and offer recovery. Show the incoming panel and resolved actions before adding it. At 12 profiles, explain how to export or remove a profile safely. Never overwrite an existing panel on import.
