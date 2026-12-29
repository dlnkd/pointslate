# Updating PointSlate, and going back

PointSlate doesn't update itself. It has no network, and it comes as a file, so there is no place where Flatpak could
look for a newer one: `flatpak update` leaves it as it is. A newer build is a newer file, installed over the old one.

## Before

Nothing has to be done first. Your slates, the one in use, and the slate's place and size stay through an update.
Going back is another matter: see below.

If a slate matters to you, export it all the same: mark it in the editing window, then **Export…**. That file is yours
and outside PointSlate, and this build or a newer one can add it again with **Import…**. It has that one slate, without
its images, and not where the slate is on the screen.

To keep everything, end PointSlate and copy its folder, under a name that isn't there yet:

    cp -a ~/.var/app/com.dlnkd.PointSlate ~/PointSlate-kept-$(date +%F-%H%M)

That copy brings back everything, images and saved colors too, in the build that it was made with. To put it back, end
PointSlate, give the folder that is there another name, and copy the kept one to its place:

    mv ~/.var/app/com.dlnkd.PointSlate ~/PointSlate-aside-$(date +%F-%H%M)
    cp -a ~/PointSlate-kept-<date and time> ~/.var/app/com.dlnkd.PointSlate

Both names have to be new ones: where a folder of the name is there already, `cp` and `mv` put the folder inside it
and say nothing.

## Update

Compare the new file's SHA-256 with the one that came next to it, then install it over the old one:

    sha256sum PointSlate-<new>.flatpak
    flatpak install --user PointSlate-<new>.flatpak

Flatpak asks one thing, whether to go on, and Enter says yes. It calls this an install too. Like a first install, it
needs the internet, because Flatpak asks Flathub about the runtime. Without the internet, add `--no-deps`.

If that file is the build that is installed already, Flatpak says "This version of com.dlnkd.PointSlate is already
installed", and nothing changes.

Then **end PointSlate and start it again.** A PointSlate that is running goes on as the build from before until it is
ended, also when it is started a second time from the menu: that only shows the copy that runs. To see which build is
installed:

    flatpak run com.dlnkd.PointSlate --version

It answers `pointslate`, the version, and in brackets the first twelve characters of the commit that it was built
from, such as `pointslate 0.1.0 (0123456789ab)`. A file's name has the same version, and ends with the first seven of
those characters. Builds from before version 0.1.0 answer with the commit alone, and the first file,
`PointSlate-1504c1b.flatpak`, doesn't know the question and answers with an error.

The permission for the keyboard is not kept through this, as it is not kept through any end of PointSlate: the first
press on a button asks for it again. Only if you ticked "Don't ask again at the next start" does it come back by itself. A slate that was hidden is on the screen again.

## Going back

Install the older file the same way, over the newer one, then end PointSlate and start it again:

    flatpak install --user PointSlate-<old>.flatpak

Keep the file of a build that works for you until the next one has done so too. Flatpak keeps no older build to go
back to.

Whether the older build can read your slates depends on what is in them. PointSlate writes a slate in the oldest form
that can hold it:

| Form | What needs it | Builds that read it |
|---|---|---|
| 1 | Nothing: three columns, two rows, Ctrl with or without Shift, the first 12 icons and six colors | All |
| 3 | More columns or rows | Test builds from 2026-12-27 on |
| 4 | Other shortcuts, a color of your own, or a blank slate | The same, but not the first of them |
| 5 | Images, opacity, buttons wider than two places, the newer icons or none, a text color, hidden shortcut text, or the button that drags the slate | The newest. What was added to this form last, a text color and no icon, only `bcb10f2` and `3e0e0e6` or later read. |

If an older build has to read them, keep a copy of the folder as above before you update, and put it back with the older
build. The slate's place and size are saved in a newer form too: an older build puts the slate in its usual corner.

## What an older build does with a newer form

It can't read that file, and this is what it does:

- It leaves the file as it is. Starting, looking and ending change nothing in it, so after the update back to the newer
  build everything is there again.
- It shows the slates from before the last save if it can read those, and otherwise the two that it comes with. It
  says that your saved slates can't be read, and its editing window says that the file was written by a newer version
  of PointSlate, unless what is new is only a part that it doesn't know: then it calls the file damaged.
- Whatever would have to be saved asks first: saving a draft, and every change to the list. Only the
  answer **Save anyway** puts something in the file's place. The file is then kept next to it as
  `panels.unreadable-1.json`, or with the next number that is free.
- A slate that was exported in a newer form is not added: "The file is for a newer version of PointSlate." That file is
  left as it is too.
- The file with the slate's place and size is not kept in that way. A build that can't read it writes that file anew
  when you next move the slate.

## What is kept, and where

In `~/.var/app/com.dlnkd.PointSlate/`:

| File | What it is |
|---|---|
| `config/pointslate/panels.json` | Your slates, and which one is in use |
| `config/pointslate/panels.backup.json` | The same from before the last change to the slates. Putting another slate in use isn't such a change. In the editing window, **Restore previous save** takes the slate that is being edited from it. The rest of it only comes back by hand. |
| `config/pointslate/panels.unreadable-1.json` | A file that PointSlate couldn't read and that you chose to replace |
| `config/pointslate/images/` | Copies of the images that your slates use |
| `config/pointslate/colors.json` | The colors that you saved |
| `.local/state/pointslate/placement.json` | Where the slate is, how large, and the space around its buttons |
| `.local/state/pointslate/window-size` | The size that you gave the editing window |

To go back to one of these files by hand:

1. End PointSlate.
2. Give `panels.json` another name, such as `panels.older.json`, so that it isn't lost.
3. Copy the file that you want to `panels.json`.

PointSlate reads it at the next start. If it can't, it says so and leaves it as it is.

Removing PointSlate with `flatpak uninstall --user com.dlnkd.PointSlate` leaves all of this where it is, for the next
install. `--delete-data` removes it too.
