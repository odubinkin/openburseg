# Third-party software, graphics and font notices

Keep this file, the text files in the [licenses directory](licenses/)
and the OpenBurseg [license](LICENSE) together when packaging the software.
These notices grant no rights to the cartridge image or extracted game data.
The user-created browser pack stays separate from the distribution.

## Bundled components

- The native and WebAssembly graphical builds embed the default miniquad
  logo in three window icon sizes (16×16, 32×32 and 64×64 pixels).
  The images come from `src/default_icon.rs` in miniquad 0.4.11.
  See the [miniquad notice](licenses/MIT.txt).
- The same builds include the 16×30 pixel combo box background from
  `src/ui/combobox.img` in macroquad 0.4.16. See the
  [macroquad notice](licenses/MIT.txt).
- Macroquad embeds [ProggyClean.ttf](https://github.com/bluescan/proggyfonts)
  in graphical builds. Copyright (c) 2004, 2005 Tristan Grimmer.
  The [upstream MIT license](https://github.com/bluescan/proggyfonts/blob/master/LICENSE)
  is reproduced in [MIT.txt](licenses/MIT.txt).
- The browser loader includes `js/gl.js` from miniquad under the same
  [MIT terms](licenses/MIT.txt) as the crate. The loader credits Emscripten
  ([license](https://github.com/emscripten-core/emscripten/blob/main/LICENSE),
  [authors](https://github.com/emscripten-core/emscripten/blob/main/AUTHORS)).
  Miniquad also credits [Makepad](https://github.com/makepad/makepad/blob/master/LICENSE)
  for portions of its Apple platform support. Both notices are in MIT.txt.
- [Additional.txt](licenses/Additional.txt) includes notices for Unicode
  data, xi-unicode, NeuQuant in color_quant and the JPEG transform in image.
  The JPEG transform
  is based in part on the work of the Independent JPEG Group.
  [Math.txt](licenses/Math.txt) includes the notices for libm and the
  math routines in fontdue.

## Locked packages

The table covers all external entries in Cargo.lock, including build and
target-specific dependencies. Features and target determine which ones
ship. For alternative licenses this collection uses MIT where offered.
Additional component terms still apply. Check the actual artifacts,
toolchain and system libraries separately before distribution. Refresh
this inventory and the license texts when updating dependencies.

The texts come from the listed crates with these supplements.

- RustAudio supplies the notices for [dasp_frame](https://github.com/RustAudio/dasp/blob/221b81038c528bf3fc364a8ab5cc4b2e52f7dbfc/LICENSE-MIT)
  and [dasp_sample](https://github.com/RustAudio/dasp/blob/97c3bb9b2363c0b46ac1633858bf1054fd02a980/LICENSE-MIT).
- The [malloc_buf](https://github.com/SSheldon/malloc_buf/blob/master/LICENSE)
  and [ndk-sys](https://github.com/rust-windowing/android-ndk-rs/blob/7c4da9eb7a3e7cc3b446579b30aed3c260fb61b2/LICENSE-MIT)
  notices use their upstream repositories. The two Windows GNU import
  packages share the winapi project notice.
- The published [quad-rand](https://docs.rs/crate/quad-rand/0.2.3/source/Cargo.toml)
  and [quad-snd](https://docs.rs/crate/quad-snd/0.2.8/source/Cargo.toml)
  packages lack separate license files. Their entries give the manifest
  authors and the standard [MIT text](https://opensource.org/license/mit).

| Package | Version | Manifest license | Notices |
| --- | --- | --- | --- |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| allocator-api2 | 0.2.22 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| audir-sles | 0.1.0 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| audrey | 0.3.0 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| autocfg | 1.5.1 | Apache-2.0 OR MIT | [MIT](licenses/MIT.txt) |
| bitflags | 1.3.2 | MIT/Apache-2.0 | [MIT](licenses/MIT.txt) |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | [MIT](licenses/MIT.txt) |
| byteorder | 1.5.1 | Unlicense OR MIT | [MIT](licenses/MIT.txt) |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| color_quant | 1.1.0 | MIT | [MIT](licenses/MIT.txt), [Additional](licenses/Additional.txt) |
| core_maths | 0.1.1 | MIT | [MIT](licenses/MIT.txt) |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| dasp_frame | 0.11.0 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| dasp_sample | 0.11.0 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | [MIT](licenses/MIT.txt) |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| foldhash | 0.1.5 | Zlib | [Additional](licenses/Additional.txt) |
| fontdue | 0.9.5 | MIT OR Apache-2.0 OR Zlib | [MIT](licenses/MIT.txt), [Additional](licenses/Additional.txt), [Math](licenses/Math.txt) |
| glam | 0.27.0 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| hound | 3.5.1 | Apache-2.0 | [Additional](licenses/Additional.txt) |
| image | 0.24.9 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt), [Additional](licenses/Additional.txt) |
| lewton | 0.9.4 | MIT/Apache-2.0 | [MIT](licenses/MIT.txt) |
| libc | 0.2.191 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| libm | 0.2.16 | MIT | [Math](licenses/Math.txt) |
| macroquad | 0.4.16 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| macroquad_macro | 0.1.8 | MIT/Apache-2.0 | [MIT](licenses/MIT.txt) |
| malloc_buf | 0.0.6 | MIT | [MIT](licenses/MIT.txt) |
| maybe-uninit | 2.0.0 | Apache-2.0 OR MIT | [MIT](licenses/MIT.txt) |
| miniquad | 0.4.11 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| ndk-sys | 0.2.2 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| objc-rs | 0.2.8 | MIT | [MIT](licenses/MIT.txt) |
| ogg | 0.7.1 | BSD-3-Clause | [Additional](licenses/Additional.txt) |
| png | 0.17.16 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| quad-alsa-sys | 0.3.2 | MIT | [MIT](licenses/MIT.txt) |
| quad-rand | 0.2.3 | MIT | [MIT](licenses/MIT.txt) |
| quad-snd | 0.2.8 | MIT/Apache-2.0 | [MIT](licenses/MIT.txt) |
| quote | 1.0.47 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| simd-adler32 | 0.3.10 | MIT | [MIT](licenses/MIT.txt) |
| smallvec | 0.6.14 | MIT/Apache-2.0 | [MIT](licenses/MIT.txt) |
| syn | 2.0.119 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | [MIT](licenses/MIT.txt) |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | [MIT](licenses/MIT.txt), [Additional](licenses/Additional.txt) |
| winapi | 0.3.9 | MIT/Apache-2.0 | [MIT](licenses/MIT.txt) |
| winapi-i686-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | [MIT](licenses/MIT.txt) |
| winapi-x86_64-pc-windows-gnu | 0.4.0 | MIT/Apache-2.0 | [MIT](licenses/MIT.txt) |
| zlib-rs | 0.6.9 | Zlib | [Additional](licenses/Additional.txt) |

## Additional packages for network play

The following dependency notices are grouped by license text in [Additional.txt](licenses/Additional.txt) and
[Additional-continued.txt](licenses/Additional-continued.txt).

| Package | Version | Manifest license | Notices |
| --- | --- | --- | --- |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| blake3 | 1.8.9 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception | [Additional](licenses/Additional.txt) |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| bytes | 1.12.2 | MIT | [Additional](licenses/Additional.txt) |
| cc | 1.15.0 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| data-encoding | 2.11.1 | MIT | [Additional](licenses/Additional.txt) |
| digest | 0.10.7 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| generic-array | 0.14.7 | MIT | [Additional](licenses/Additional.txt) |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| http | 1.6.0 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| httparse | 1.10.1 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| itoa | 1.0.19 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | [Additional continued](licenses/Additional-continued.txt) |
| rand | 0.9.5 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| rand_core | 0.9.5 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| ring | 0.17.14 | Apache-2.0 AND ISC | [Additional continued](licenses/Additional-continued.txt) |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | [Additional continued](licenses/Additional-continued.txt) |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| rustls-webpki | 0.103.17 | ISC | [Additional continued](licenses/Additional-continued.txt) |
| sha1 | 0.10.7 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| shlex | 2.0.1 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| subtle | 2.6.1 | BSD-3-Clause | [Additional continued](licenses/Additional-continued.txt) |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| tungstenite | 0.28.0 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| typenum | 1.20.1 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| untrusted | 0.9.0 | ISC | [Additional continued](licenses/Additional-continued.txt) |
| utf-8 | 0.7.6 | MIT OR Apache-2.0 | [Additional](licenses/Additional.txt) |
| version_check | 0.9.5 | MIT/Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [Additional](licenses/Additional.txt) |
| wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [Additional](licenses/Additional.txt) |
| webpki-roots | 0.26.11 | CDLA-Permissive-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | [Additional continued](licenses/Additional-continued.txt) |
| wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [Additional](licenses/Additional.txt) |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | [Additional continued](licenses/Additional-continued.txt) |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | [Additional continued](licenses/Additional-continued.txt) |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | [Additional continued](licenses/Additional-continued.txt) |

## Additional packages for the desktop file dialog

See [Additional-continued.txt](licenses/Additional-continued.txt) for the MIT notices.

| Package | Version | License |
| --- | --- | --- |
| block2 | 0.6.2 | MIT |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT |
| objc2 | 0.6.5 | MIT |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT |
| objc2-encode | 4.1.0 | MIT |
| objc2-foundation | 0.3.2 | MIT |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 |
| pollster | 0.4.0 | Apache-2.0/MIT |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib |
| rfd | 0.17.2 | MIT |
| tokio | 1.55.1 | MIT |
| wasm-bindgen-futures | 0.4.80 | MIT OR Apache-2.0 |
