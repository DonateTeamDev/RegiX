@echo off
set root=%~dp0
set build=%~dp0\target\debug
cargo build
if errorlevel 1 echo. && echo BUILD FAILED! && pause && exit /b 1
if not exist build mkdir build
copy %build%\regix.exe %root%\build\RegiX.exe
if errorlevel 1 echo. && echo COPY FAILED! && pause && exit /b 1
echo Deleting files in target\...
rmdir /s /q target\
echo BUILD SUCCESSFUL!