# What PointSlate is built from

PointSlate itself is free software under the MIT license: the file `LICENSE` has its text.

It is built from other people's free software. This is the list, with the license that each part states. The texts
themselves are in the package, in `share/licenses/com.dlnkd.PointSlate/`, with a folder for each part that is in the
package or in the program, and one for PointSlate's own.

## In the package, next to the program

| Part | Version | License |
|---|---|---|
| gtk4-layer-shell | 1.3.0 | MIT |

## Needed, and not in the package

The GNOME Platform runtime, version 51, from Flathub: GTK 4 and everything that it needs. Flatpak installs it
once for all programs that use it.

## In the program

Rust's standard library, of the Rust that the runtime's SDK has (MIT OR Apache-2.0, with parts under other licenses
that its own notices name), and 70 crates. 34 more crates are only used to build it, and their
texts are not in the package.

| Crate | Version | License | |
|---|---|---|---|
| ashpd | 0.14.3 | MIT | in the program |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | to build it |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | to build it |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | in the program |
| cairo-rs | 0.22.11 | MIT | in the program |
| cairo-sys-rs | 0.22.9 | MIT | in the program |
| cc | 1.15.0 | MIT OR Apache-2.0 | to build it |
| cfg-expr | 0.20.11 | MIT OR Apache-2.0 | to build it |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | in the program |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | in the program |
| endi | 1.1.1 | MIT | in the program |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 | in the program |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 | to build it |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | to build it |
| field-offset | 0.3.7 | MIT OR Apache-2.0 | in the program |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | to build it |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | in the program |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | in the program |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | in the program |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | in the program |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | to build it |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | in the program |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | in the program |
| gdk-pixbuf | 0.22.11 | MIT | in the program |
| gdk-pixbuf-sys | 0.22.9 | MIT | in the program |
| gdk4 | 0.11.5 | MIT | in the program |
| gdk4-sys | 0.11.5 | MIT | in the program |
| gdk4-wayland | 0.11.5 | MIT | in the program |
| gdk4-wayland-sys | 0.11.5 | MIT | in the program |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | in the program |
| gio | 0.22.11 | MIT | in the program |
| gio-sys | 0.22.11 | MIT | in the program |
| glib | 0.22.11 | MIT | in the program |
| glib-macros | 0.22.11 | MIT | to build it |
| glib-sys | 0.22.11 | MIT | in the program |
| glib-unix | 0.22.8 | MIT | in the program |
| glib-unix-sys | 0.22.9 | MIT | in the program |
| gobject-sys | 0.22.9 | MIT | in the program |
| graphene-rs | 0.22.8 | MIT | in the program |
| graphene-sys | 0.22.9 | MIT | in the program |
| gsk4 | 0.11.5 | MIT | in the program |
| gsk4-sys | 0.11.5 | MIT | in the program |
| gtk4 | 0.11.5 | MIT | in the program |
| gtk4-layer-shell | 0.9.0 | MIT | in the program |
| gtk4-layer-shell-sys | 0.7.0 | MIT | in the program |
| gtk4-macros | 0.11.5 | MIT | to build it |
| gtk4-sys | 0.11.5 | MIT | in the program |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | to build it |
| heck | 0.5.0 | MIT OR Apache-2.0 | to build it |
| hex | 0.4.3 | MIT OR Apache-2.0 | in the program |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | to build it |
| itoa | 1.0.19 | MIT OR Apache-2.0 | in the program |
| libc | 0.2.191 | MIT OR Apache-2.0 | in the program |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | in the program |
| log | 0.4.35 | MIT OR Apache-2.0 | in the program |
| memchr | 2.8.4 | Unlicense OR MIT | in the program |
| memoffset | 0.9.1 | MIT | in the program |
| ordered-stream | 0.2.0 | MIT OR Apache-2.0 | in the program |
| pango | 0.22.9 | MIT | in the program |
| pango-sys | 0.22.11 | MIT | in the program |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | in the program |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | to build it |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | to build it |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | to build it |
| quick-xml | 0.41.0 | MIT | to build it |
| quote | 1.0.47 | MIT OR Apache-2.0 | to build it |
| reis | 0.7.1 | MIT | in the program |
| rustix | 1.1.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | in the program |
| serde | 1.0.230 | MIT OR Apache-2.0 | in the program |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | in the program |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | to build it |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | in the program |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | to build it |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 | to build it |
| shlex | 2.0.1 | MIT OR Apache-2.0 | to build it |
| slab | 0.4.12 | MIT | in the program |
| smallvec | 1.16.6 | MIT OR Apache-2.0 | in the program |
| syn | 2.0.119 | MIT OR Apache-2.0 | to build it |
| syn | 3.0.10 | MIT OR Apache-2.0 | to build it |
| system-deps | 9.0.1 | MIT OR Apache-2.0 | to build it |
| target-lexicon | 0.13.5 | Apache-2.0 WITH LLVM-exception | to build it |
| toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | to build it |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | to build it |
| toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 | to build it |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | to build it |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | to build it |
| uuid | 1.29.3 | Apache-2.0 OR MIT | in the program |
| version-compare | 0.2.2 | MIT | to build it |
| wayland-backend | 0.3.17 | MIT | in the program |
| wayland-client | 0.31.15 | MIT | in the program |
| wayland-protocols | 0.32.13 | MIT | in the program |
| wayland-protocols-plasma | 0.3.12 | MIT | in the program |
| wayland-scanner | 0.31.11 | MIT | to build it |
| wayland-sys | 0.31.11 | MIT | in the program |
| winnow | 1.0.5 | MIT | in the program |
| xkbcommon | 0.9.0 | MIT | in the program |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib | in the program |
| zbus | 6.7.0 | MIT | in the program |
| zbus_macros | 6.7.0 | MIT | to build it |
| zbus_utils | 6.2.0 | MIT | in the program |
| zcheapstr | 1.4.0 | MIT | in the program |
| zmij | 1.0.23 | MIT | in the program |
| zocket | 0.2.1 | MIT | in the program |
| zruntime | 0.2.5 | MIT | in the program |

## Crates in the program that carry more than their own license

What a crate's code is made from can have a license of its own. For these crates the package has those texts too, in
the crate's folder.

| Crate | Also in the package for it |
|---|---|
| wayland-client 0.31.15 | `PROTOCOL-NOTICES.txt`, with what 1 protocol file says about itself |
| wayland-protocols 0.32.13 | `protocols/COPYING`, `PROTOCOL-NOTICES.txt`, with what 54 protocol files say about themselves |
| wayland-protocols-plasma 0.3.12 | `plasma-wayland-protocols/COPYING.LIB`, `plasma-wayland-protocols/LICENSES/BSD-3-Clause.txt`, `plasma-wayland-protocols/LICENSES/CC0-1.0.txt`, `plasma-wayland-protocols/LICENSES/LGPL-2.1-or-later.txt`, `plasma-wayland-protocols/LICENSES/MIT-CMU.txt`, `plasma-wayland-protocols/LICENSES/MIT.txt`, `PROTOCOL-NOTICES.txt`, with what 29 protocol files say about themselves |

PointSlate's own code uses `keystate` from wayland-protocols-plasma. The file that describes it,
`keystate.xml`, states LGPL-2.1-or-later. For that part, every build that is passed on has its source at the
same place, so that it can be changed and built again.

## Pictures

Most of the pictures for buttons come from [Lucide](https://lucide.dev), under the ISC License, and some of those from
Feather, under the MIT License. The package has both texts, from `packaging/lucide/LICENSE`. `tools/icons.py` lists the
pictures, and writes them into the program's source.
## How this page is made

`tools/third_party.py` writes it from what Cargo builds with the versions in `Cargo.lock`, and `check.sh` holds it
against that. `tools/licenses.py` puts the texts into the package while it is built.
