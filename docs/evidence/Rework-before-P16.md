# Rework before P16 · Evidence

Result: **passed in the test VM**, 2026-12-22. This is not a task of the plan. It changes how the windows from P11 to P15 fit together, before testers see them. Nothing that those tasks promised is gone, and all of their checks pass again.

![The grip opens the panel's own window; while the editor is open, the panel is only its grip](Rework-before-P16.png)

## What changed

- **The grip opens the panel's own window,** called "Panel": the corner, the size and the screen, Reset placement, Collapse and Quit PointSlate. Starting PointSlate again opens it too. Before, they were in different places.
- **The editor only edits.** While it is open, the panel in use is only its grip, in its corner, and the grip leads back to the editor. So the editor has room for two columns again: the draft on the left, and what can be changed about a button on the right.
- **"Restore previous save" is a button in the editor.** Undo only takes back changes to the draft. Before, Undo in a new draft reached back to the save before, which nothing on the screen said.
- **An empty place gets a button from Add,** with a shortcut of the user's own, or from the list of actions, with a preset.
- **The panel says "Paused" while one of PointSlate's windows is open,** with the pause icon, and the line below says why.
- **The code for the panel is in four files instead of one:** placement, keyboard access and the editor window have their own. Nothing was changed in that step.

Two things were looked at and left as they are, by the user's decision: the default corner stays bottom right, and any change of screens still pauses the panel, not only a change of the panel's own screen.

## Checks

Commit `dc3aff7`, as a Flatpak (SHA-256 `73142b899f9bc420fad64be2978e20332448bcab08cd6a3f61d385464748589b`) on Fedora KDE with Plasma 6.8.4. Every check of the earlier tasks ran against it, changed where a step now goes another way:

| Check | Passed |
|---|---|
| P13, the editor, with a new part for the grip while editing | 54 of 54 |
| P14, arranging buttons | 51 of 51 |
| P15, saving | 53 of 53 |
| P11, placement and screens | 166 of 166 |
| P12, first use | 54 of 54, and its window part on the build without a package, 11 of 11 |
| P02 and P03, the panel and keyboard access | 46 of 46 and 48 of 48 |
| P10, the states | 55 of 55 |
| T01 to T04, P05, P06, P07's lock, P08's first start, held, sticky and quick | 37, 19, 70, 7 and 27 |

That is 687 on the Flatpak. A clean checkout of the commit builds in a new container and passes the build check, with 111 unit tests (GTK 4.18.6, GTK 4 Layer Shell 1.0.4).

## Review

A reviewer that had not seen the work read all of it, and compared the split of the code line by line with what was there before: it is only a move. It found no serious problem, and these, which are fixed in `dc3aff7`:

- **A double-click on Add** added a button and took it away again, because Add becomes Remove once there is a button. Remove right after Add is ignored now.
- **Collapse while the editor was open** left a grip that did nothing visible. The grip, and a second start of PointSlate, now lead to the editor for as long as it is open.
- **Words:** the grip of a whole panel is "Panel settings" for screen readers, and the status no longer says "Editing" when it is the panel's own window that is open.

Not changed: the panel goes under PointSlate's own windows when one of them could reach it. That is worked out without the window's title bar, so on a screen where it is a close call, the panel can lie over the window's edge by that much.

## What this run did not repeat

- T10 on a real desktop with two real monitors, and anything on real touch hardware: that is P16a.
- An earlier run of the same checks on the commit before the review's fixes passed too, except for seven steps that failed for a reason outside the build: two check files were changed while that run was using them.
- While the editor is open, Quit is only reachable if the panel's own window was opened first. Otherwise the editor has to be closed before PointSlate can be quit from the grip.
