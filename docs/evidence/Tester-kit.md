# The test build for P16 · What was tried

2026-12-23, in the test VM: Fedora KDE 45 with Plasma 6.8.4, Flatpak 1.18.6. This is not a task of the plan. It is the record for the test build and the pages in [docs/tester/](../tester/README.md), which P16 needs before the first tester.

## The build

`PointSlate-test-7f1891d.flatpak`, SHA-256 `7fd7f07f2d0fefdd3511b28fcf254ab0608250579f2288c308b43d0ddeb68602`, 1,259,648 bytes.

It is made from the same build as the Flatpak that passed P19's full run (981 checks, [record](P19.md)): the program in both is the one with the commit `c4543548b6ce1445032e83369bae964f78b0011ac9c4f460f2eac04b6e124326` in Flatpak's own count. The file differs, because it was wrapped again with the place its runtime comes from (`flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo`).

## Why it was wrapped again

A user was made in the VM for this, with nothing set up. For that user, the file that the checks install fails:

    error: The application com.dlnkd.PointSlate/x86_64/master requires the runtime org.gnome.Platform/x86_64/51 which was not found

The checks never met this, because their user has Flathub set up. The test build of P12 has the same fault, and its quick start promised that the runtime would be fetched.

## A first install, twice

The new user installed the test build in a terminal, with Enter as the answer to every question. Once with no Flathub anywhere, and once with Flathub set up for the whole computer but not for the user, as Plasma's Discover does it. Both times the same three questions came, and the same things arrived:

    The application com.dlnkd.PointSlate depends on runtimes from:
      https://dl.flathub.org/repo/
    Configure this as new remote 'flathub' [Y/n]:
    Required runtime for com.dlnkd.PointSlate/x86_64/master (runtime/org.gnome.Platform/x86_64/51) found in remote flathub
    Do you want to install it? [Y/n]:
    com.dlnkd.PointSlate permissions:
        wayland     dbus access [1]
        [1] org.mpris.MediaPlayer2.*
            ID                                    Branch      Op Remote            Download
     1.     org.freedesktop.Platform.GL.default   26.08       i  flathub           < 150.5 MB
     2.     org.freedesktop.Platform.GL.default   26.08-extra i  flathub           < 150.6 MB
     3.     org.freedesktop.Platform.codecs-extra 26.08-extra i  flathub            < 15.8 MB
     4.     org.gnome.Platform.Locale             51          i  flathub           < 392.0 MB
     5.     org.gnome.Platform                    51          i  flathub           < 435.0 MB
     6.     com.dlnkd.PointSlate                  master      i  pointslate-origin 0 bytes
    Proceed with these changes to the user installation? [Y/n]:

Afterwards the user had PointSlate with the commit above, the permissions `sockets=wayland` and `org.mpris.MediaPlayer2.*=talk` and no others, Flathub as a place to install from, and 2.5 GB more on the disk. With an answer of "no" to the first question, nothing is installed, and the error above is shown.

Flatpak only asks in a terminal. With its answers piped in, it takes "no" by itself.

## From "not installed" to the first shortcut

With the test build's file in the usual test session: `tools/vm/p08.py first`, 7 of 7. It uninstalls PointSlate with its data, installs the file with one command, starts PointSlate from the app menu, taps in preview, allows the keyboard in Plasma's question, taps before arming, arms the panel and sends one shortcut, and ends the permission in Plasma's tray, after which nothing is sent.

## What the system keeps

Started from the app menu, PointSlate's lines go into the user's journal, under `app-flatpak-com.dlnkd.PointSlate-….scope`:

    panels: revision 0
    panel: bottom-right standard on None
    support: yes
    panel: bottom-right standard on Some(("Virtual-1", 1280, 800))

So the pages for testers say that the system keeps these lines, what is in them and what is not.

## The pages

A reader that had not seen them held each sentence against the program's code, the package and the earlier records. What it found is corrected in the pages: among other things, that PointSlate "can't see what you type" was more than is true, since the desktop tells it whether Shift, Ctrl, Alt or Meta is held; that with several keyboard layouts it may press Shift in its own window; what Plasma's question really says; that the panel goes behind other windows while the permission is asked for; that this build doesn't start in an X11 session; and what installing fetches and leaves behind.

## Not tried

- Nobody has followed the pages. That is what P16 is.
- The new user only installed. The program was started in the usual test session, from the same file.
- Kubuntu and Plasma 6.6 with this build, real hardware, and a computer that isn't a VM.
- Removing it again as the pages say, and what Flatpak does where the runtime is already installed for the whole computer.
