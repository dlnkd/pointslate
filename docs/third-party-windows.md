# What PointSlate for Windows is built from

PointSlate itself is free software under the MIT license: the file `LICENSE` has its text. It is built from other
people's free software. The license texts of all of it are in the folder `licenses` of the installed program.

## Next to the program

GTK 4 and the libraries that it needs, as Fedora builds them for Windows. `licenses/LIBRARIES.txt` in the installed
program names each file with the package that it is from, its version and its license. Several are under the LGPL: they
are files of their own, so that they can be replaced, and their sources are Fedora's source packages of those versions.

## In the program

Rust's standard library, of the Rust that Fedora has (MIT OR Apache-2.0, with parts under other licenses that its own
notices name), and 48 crates. 27 more crates are only used to build it.

| Crate | Version | License | |
|---|---|---|---|
| autocfg | 1.5.2 | Apache-2.0 OR MIT | to build it |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | in the program |
| cairo-rs | 0.22.11 | MIT | in the program |
| cairo-sys-rs | 0.22.9 | MIT | in the program |
| cfg-expr | 0.20.11 | MIT OR Apache-2.0 | to build it |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | to build it |
| field-offset | 0.3.7 | MIT OR Apache-2.0 | in the program |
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
| gio | 0.22.11 | MIT | in the program |
| gio-sys | 0.22.11 | MIT | in the program |
| glib | 0.22.11 | MIT | in the program |
| glib-macros | 0.22.11 | MIT | to build it |
| glib-sys | 0.22.11 | MIT | in the program |
| gobject-sys | 0.22.9 | MIT | in the program |
| graphene-rs | 0.22.8 | MIT | in the program |
| graphene-sys | 0.22.9 | MIT | in the program |
| gsk4 | 0.11.5 | MIT | in the program |
| gsk4-sys | 0.11.5 | MIT | in the program |
| gtk4 | 0.11.5 | MIT | in the program |
| gtk4-macros | 0.11.5 | MIT | to build it |
| gtk4-sys | 0.11.5 | MIT | in the program |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | to build it |
| heck | 0.5.0 | MIT OR Apache-2.0 | to build it |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | to build it |
| itoa | 1.0.19 | MIT OR Apache-2.0 | in the program |
| libc | 0.2.191 | MIT OR Apache-2.0 | in the program |
| memchr | 2.8.4 | Unlicense OR MIT | in the program |
| memoffset | 0.9.1 | MIT | in the program |
| pango | 0.22.9 | MIT | in the program |
| pango-sys | 0.22.11 | MIT | in the program |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | in the program |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | to build it |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | to build it |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | to build it |
| quote | 1.0.47 | MIT OR Apache-2.0 | to build it |
| serde | 1.0.230 | MIT OR Apache-2.0 | in the program |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | in the program |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | in the program |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 | to build it |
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
| version-compare | 0.2.2 | MIT | to build it |
| windows | 0.62.2 | MIT OR Apache-2.0 | in the program |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | in the program |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | in the program |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | in the program |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | to build it |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | to build it |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | in the program |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | in the program |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | in the program |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | in the program |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | in the program |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | in the program |
| winnow | 1.0.5 | MIT | to build it |
| zmij | 1.0.23 | MIT | in the program |

The pictures for buttons come from [Lucide](https://lucide.dev), under the ISC License, and some of those from Feather,
under the MIT License.

`tools/third_party.py` writes this page from what Cargo builds with the versions in `Cargo.lock`, and `check.sh` holds
it against that.
