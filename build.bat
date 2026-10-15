@echo off
rem Нужен MinGW-w64 (gcc, windres) в PATH.  Requires MinGW-w64 (gcc, windres) in PATH.
rem lang.h уже сгенерирован (python tools\genlang.py lang.h 11 - только если правите переводы).
windres rbxclean.rc -O coff -o rbxclean_res.o || exit /b 1
gcc -Os -s -municode -mwindows -static -ffunction-sections -fdata-sections -Wl,--gc-sections ^
    rbxclean.c rbxclean_res.o -o rbxclean.exe -lcomctl32 -lshell32 -lshlwapi -ladvapi32 || exit /b 1
echo OK
dir rbxclean.exe
