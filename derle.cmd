@echo off
cd /d "%~dp0"
rem Kullanici adi iceren klasor yollari exe'ye yazilmasin.
set "CARGO_ENCODED_RUSTFLAGS="
set "RUSTFLAGS="
cargo rustc --release --offline -- --remap-path-prefix "%USERPROFILE%=~" -C link-arg=/PDBALTPATH:katman.pdb || exit /b 1
if exist Katman.exe .\Katman.exe --dur
ping -n 2 127.0.0.1 >nul
copy /y target\release\katman.exe Katman.exe >nul || (echo Katman acik, once kapat & exit /b 1)
echo Hazir: Katman.exe