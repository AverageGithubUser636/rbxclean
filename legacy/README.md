# Legacy C implementation (1.x)

This folder contains the original single-file C + WinAPI version of Roblox Cleaner
(`rbxclean.c`, `lang.h`, `build.bat`), kept for historical reference. It is no longer built or
shipped; the current application lives in [`src/`](../src) and is built with Cargo.

The archived `build.bat` was written for the 1.x tree layout (MinGW-w64 `gcc`/`windres` plus the
resource files next to the sources); it is not wired into the current build.
