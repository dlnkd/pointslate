# Updating PointSlate, and going back

PointSlate doesn't update itself. It has no network, and it comes as a file, so there is no place where Flatpak could
look for a newer one: `flatpak update` leaves it as it is. A newer build is a newer file, installed over the old one.

## Before

Nothing has to be done first. Your panels, the one in use, and the panel's place and size stay through an update, and
through going back.

If a panel matters to you, export it all the same: **Panels**, then **Export…**. That file is yours and outside
PointSlate, and every build so far can add it again with **Import…**. It has that one panel, and not which panel is in
use or where the panel is on the screen.

To keep everything, end PointSlate and copy its folder, under a name that isn't there yet:

    cp -a ~/.var/app/com.dlnkd.PointSlate ~/PointSlate-kept-$(date +%F-%H%M)

That copy brings back every panel, the one in use, and the panel's place and size, in either build. To put it back, end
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

The permission for the keyboard is not kept through this, as it is not kept through any end of PointSlate: the new
start is a preview again until you press Enable.

## Going back

Install the older file the same way, over the newer one, then end PointSlate and start it again:

    flatpak install --user PointSlate-<old>.flatpak

Keep the file of a build that works for you until the next one has done so too. Flatpak keeps no older build to go
back to.

Your panels stay. Every build so far writes them in the same form, so the older build reads what the newer one saved.

## If a newer build ever saves in a newer form

No build does yet. When one does, an older build can't read that file, and this is what it does then:

- It leaves the file as it is. Starting, looking and ending change nothing in it, so after the update back to the newer
  build everything is there again.
- It shows the panels from before the last save if it can read those, and otherwise the two that it comes with. It
  says "Your saved panel can't be read. Press Edit to see what can be done.", and the editor says that the file was
  written by a newer version of PointSlate.
- Whatever would have to be saved asks first: **Save panel** in the editor, and every change in **Panels**. Only the
  answer **Save anyway** puts something in the file's place. The file is then kept next to it as
  `panels.unreadable-1.json`, or with the next number that is free.
- A panel that was exported in a newer form is not added: "The file is for a newer version of PointSlate." That file is
  left as it is too.
- The file with the panel's place and size is not kept in that way. A build that can't read it puts the panel in its
  usual corner, and writes that file anew when you next move the panel.

## What is kept, and where

In `~/.var/app/com.dlnkd.PointSlate/`:

| File | What it is |
|---|---|
| `config/pointslate/panels.json` | Your panels, and which one is in use |
| `config/pointslate/panels.backup.json` | The same from before the last change to the panels. Putting another panel in use isn't such a change. In the editor, **Restore previous save** takes the panel that is being edited from it. The rest of it only comes back by hand. |
| `config/pointslate/panels.unreadable-1.json` | A file that PointSlate couldn't read and that you chose to replace |
| `.local/state/pointslate/placement.json` | Where the panel is, and how large |

To go back to one of these files by hand:

1. End PointSlate.
2. Give `panels.json` another name, such as `panels.older.json`, so that it isn't lost.
3. Copy the file that you want to `panels.json`.

PointSlate reads it at the next start. If it can't, it says so and leaves it as it is.

Removing PointSlate with `flatpak uninstall --user com.dlnkd.PointSlate` leaves all of this where it is, for the next
install. `--delete-data` removes it too.
