@echo off
setlocal
cd /d "%~dp0" || exit /b 1
if not exist sdk\CPP\7zip\Archive\IArchive.h exit /b 1
if not exist bin\7z.dll exit /b 1
if not exist build-files mkdir build-files
set "CSC=%windir%\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
"%CSC%" /nologo /out:build-files\IconMaker.exe IconMaker.cs || exit /b 1
build-files\IconMaker.exe || exit /b 1
cl /nologo /O2 /EHsc /MT /c /Fobuild-files\bridge.obj bridge.cpp || exit /b 1
rustc --edition 2021 -O -C codegen-units=1 -C target-feature=+crt-static -C panic=abort --crate-type cdylib core.rs -o build-files\HirakuCore.dll -C link-arg=build-files\bridge.obj -l oleaut32 -l ole32 -l uuid -l shell32 || exit /b 1
copy /y build-files\HirakuCore.dll bin\HirakuCore.dll >nul || exit /b 1
"%CSC%" /nologo /platform:x64 /target:winexe /win32icon:Dadbazip.ico /optimize /out:bin\Dadbazip.exe /r:System.Security.dll Ui.cs Design.cs Preferences.cs Shell.cs Meter.cs || exit /b 1
"%CSC%" /nologo /platform:x64 /target:exe /win32icon:Dadbazip.ico /optimize /out:bin\Dadbazip.Cli.exe /r:bin\Dadbazip.exe /r:System.Web.Extensions.dll Cli.cs || exit /b 1
cl /nologo /std:c++17 /O1 /EHsc /MT /utf-8 /LD /DUNICODE /D_UNICODE /guard:cf /Fobuild-files\Menu.obj Menu.cpp shlwapi.lib runtimeobject.lib advapi32.lib ole32.lib bcrypt.lib /link /OUT:bin\DadbazipMenu.dll /IMPLIB:build-files\Menu.lib /guard:cf || exit /b 1
copy /y AppxManifest.xml bin\ >nul || exit /b 1
powershell.exe -NoProfile -NonInteractive -Command "$ErrorActionPreference='Stop';$p=[IO.File]::ReadAllBytes('Dadbazip.ico');$offset=[BitConverter]::ToInt32($p,82);[IO.File]::WriteAllBytes('bin\Logo.png',$p[$offset..($p.Length-1)])" || exit /b 1
