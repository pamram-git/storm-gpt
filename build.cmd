@echo off
rem Rebuilds STORM (engine, interface, application). Options: -Check -Archive -NoPull
rem See build.ps1 for details. Runs PowerShell without changing the machine's script policy.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0build.ps1" %*
