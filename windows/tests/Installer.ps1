# Run only on a disposable Windows runner. Exercise both setup choices
# in the actual user profile, including the uninstall command in Settings.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or !$IsWindows) { throw 'Requires the Windows CI runner' }
$folder = Join-Path $env:LOCALAPPDATA 'Programs\Floxxy'
$preferences = Join-Path $env:LOCALAPPDATA Floxxy
$exe = Join-Path $folder Floxxy.exe
$link = Join-Path ([Environment]::GetFolderPath('Programs')) Floxxy.lnk
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$entry = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\Floxxy_is1'
$setup = 'target\installer\Floxxy-Setup-x64.exe'
$staged = 'target\pc\Floxxy.exe'
$version = (Get-Item $staged).VersionInfo.ProductVersion
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw "Bad program version '$version'" }

function Test-BuildPaths($file) {
    # Check both narrow and wide strings, including unaligned UTF-16LE text.
    $text = [Text.Encoding]::Latin1.GetString([IO.File]::ReadAllBytes((Resolve-Path $file).Path)).Replace([string][char]0, '')
    if ($text -match '[\\/]Users[\\/]|runneradmin|[\\/]home[\\/]runner[\\/]') {
        throw "Build machine path in $file"
    }
}

function Assert-Clean {
    foreach ($item in $folder, $link, $preferences, "HKCU:\$entry", "HKLM:\$entry") {
        if (Test-Path -LiteralPath $item) { throw "Unexpected item $item" }
    }
    if ($null -ne (Get-ItemProperty -Path $run -Name Floxxy -ErrorAction SilentlyContinue)) {
        throw 'Unexpected startup value'
    }
    if (Get-Process -Name Floxxy -ErrorAction SilentlyContinue) { throw 'Floxxy still running' }
}

function Invoke-Setup($file, $options) {
    $process = Start-Process -FilePath $file -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART $options" -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "$file exited with $($process.ExitCode)" }
}

function Assert-Installed($startup) {
    $registration = Get-ItemProperty -LiteralPath "HKCU:\$entry"
    if ($registration.DisplayVersion -ne $version -or (Test-Path "HKLM:\$entry")) {
        throw 'Missing current-user installation or unexpected machine installation'
    }
    $shell = New-Object -ComObject WScript.Shell
    if (!(Test-Path $link) -or $shell.CreateShortcut($link).TargetPath -ne $exe) {
        throw 'Missing or incorrect Start menu shortcut'
    }
    $value = (Get-ItemProperty -Path $run -Name Floxxy -ErrorAction SilentlyContinue).Floxxy
    if (($startup -and $value -ne $quoted) -or (!$startup -and $null -ne $value)) {
        throw "Wrong startup selection for startup=$startup"
    }
    foreach ($source in Get-ChildItem target\pc, LICENSE, LICENSE-ART.md -File) {
        $copy = Join-Path $folder $source.Name
        if ((Get-FileHash $copy).Hash -ne (Get-FileHash $source.FullName).Hash) {
            throw "Different file after setup: $($source.Name)"
        }
    }
    foreach ($source in Get-ChildItem target\notices -Recurse -File) {
        $relative = [IO.Path]::GetRelativePath((Resolve-Path target\notices).Path, $source.FullName)
        $copy = Join-Path $folder Notices $relative
        if ((Get-FileHash $source.FullName).Hash -ne (Get-FileHash $copy).Hash) {
            throw "Wrong licence notice: $relative"
        }
    }
    $uninstall = $registration.UninstallString.Trim('"')
    if ((Split-Path $uninstall -Parent) -ne $folder) { throw 'Unexpected uninstall command' }
    return $uninstall
}

function Test-RunningCopy($uninstall) {
    # Start the actual installed program normally. Close it through the
    # hidden host window after testing both mutex checks.
    Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class DesktopHost {
    [DllImport("user32.dll", CharSet=CharSet.Unicode)]
    public static extern IntPtr FindWindow(string type, string title);
    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)]
    public static extern bool PostMessage(IntPtr h, uint message, IntPtr w, IntPtr l);
}
'@
    $app = Start-Process $exe -PassThru
    try {
        $hostWindow = [IntPtr]::Zero
        for ($i = 0; $i -lt 100 -and !$app.HasExited; ++$i) {
            $hostWindow = [DesktopHost]::FindWindow('Floxxy.Host', 'Floxxy')
            if ($hostWindow -ne [IntPtr]::Zero) { break }
            Start-Sleep -Milliseconds 100
        }
        [uint32]$owner = 0
        $null = [DesktopHost]::GetWindowThreadProcessId($hostWindow, [ref]$owner)
        if ($owner -ne $app.Id) { throw 'Installed app failed to open its host' }
        $before = Get-InstallState
        foreach ($file in $setup, $uninstall) {
            $extra = if ($file -eq $setup) { '/TASKS=startup' } else { '' }
            $attempt = Start-Process $file -ArgumentList "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART $extra" -PassThru
            if (!$attempt.WaitForExit(30000)) { throw "Silent operation hung: $file" }
            if ($attempt.ExitCode -eq 0 -or $app.HasExited) { throw "Expected refusal while running: $file" }
            if ((Assert-Installed $false) -ne $uninstall -or (Get-InstallState) -ne $before) {
                throw "Installed state changed while running: $file"
            }
            Write-Host "PASS running app blocked $(Split-Path $file -Leaf) with exit $($attempt.ExitCode), state preserved"
        }
        if (![DesktopHost]::PostMessage($hostWindow, 0x10, 0, 0) -or !$app.WaitForExit(10000) -or $app.ExitCode -ne 0) {
            throw 'Installed app did not quit normally'
        }
        Write-Host 'PASS installed app launched normally and quit'
    } finally {
        if (!$app.HasExited) { $app.Kill() }
        $app.Dispose()
    }
}

function Get-InstallState {
    $files = Get-ChildItem $folder, $preferences, $link -Recurse -File | Sort-Object FullName
    return ($files | ForEach-Object { $_.FullName + (Get-FileHash $_.FullName).Hash }) -join '|'
}

function Set-LoginChoice($enabled) {
    if ($enabled) {
        if (!(Test-Path -LiteralPath $run)) { New-Item -Path $run | Out-Null }
        New-ItemProperty -Path $run -Name Floxxy -Value $quoted -PropertyType String | Out-Null
    } else {
        Remove-ItemProperty -Path $run -Name Floxxy
    }
}

Assert-Clean
Test-BuildPaths $staged
$quoted = '"' + $exe + '"'
$compiler = Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
if (!(Test-Path $compiler)) { $compiler = (Get-Command ISCC.exe).Source }
# ISCC.exe can have file version 0.0.0.0. Report the engine that built setup.
& $compiler "/DAppVersion=$version" windows\Floxxy.iss | Tee-Object -Variable compilerLog
if ($LASTEXITCODE -ne 0) { throw "ISCC exited with $LASTEXITCODE" }
$engine = $compilerLog | Where-Object { $_ -match 'Compiler engine version: Inno Setup [0-9.]+' } | Select-Object -First 1
if (!$engine) { throw 'Inno Setup did not report its compiler engine version' }
$engine | Add-Content -LiteralPath $env:GITHUB_STEP_SUMMARY
if ($engine.Trim() -cne "Compiler engine version: Inno Setup $env:INNO_SETUP_VERSION") {
    throw "Expected Inno Setup $env:INNO_SETUP_VERSION. Review the runner version before updating the pin. Found: $engine"
}
Write-Host "PASS Inno Setup engine matches the pinned version $env:INNO_SETUP_VERSION"
Test-BuildPaths $setup
Write-Host 'Installer bytes' (Get-Item $setup).Length
Get-FileHash $setup | Format-List

# Both development builds share the workspace version. Give the previous
# installer a lower test-only display version to verify registration updates.
$previous = 'target\previous'
& $compiler '/DAppVersion=0.0.0' "$previous\windows\Floxxy.iss"
if ($LASTEXITCODE -ne 0) { throw "Previous ISCC exited with $LASTEXITCODE" }
$oldHash = (Get-FileHash "$previous\target\pc\Floxxy.exe").Hash
if ($oldHash -eq (Get-FileHash $staged).Hash) { throw 'Upgrade test needs a different binary' }

foreach ($upgrade in $false, $true) {
    foreach ($startup in $false, $true) {
        if ($upgrade) {
            # Start with the opposite setup choice, then simulate a change
            # in the tray. Update must follow the Run value, not setup history.
            $tasks = if ($startup) { '' } else { '/TASKS=startup' }
            Invoke-Setup "$previous\$setup" $tasks
            if ((Get-FileHash $exe).Hash -ne $oldHash -or
                (Get-ItemProperty "HKCU:\$entry").DisplayVersion -ne '0.0.0') { throw 'Previous install failed' }
            Set-LoginChoice $startup
        } else {
            $tasks = if ($startup) { '/TASKS=startup' } else { '' }
            Invoke-Setup $setup $tasks
        }
        New-Item -ItemType Directory -Path $preferences -Force | Out-Null
        $settings = Join-Path $preferences settings.txt
        Set-Content $settings 'volume=25'
        Set-Content (Join-Path $preferences settings.tmp) 'volume=26'
        $saved = (Get-FileHash $settings).Hash
        if ($upgrade) { Invoke-Setup $setup '' }
        $uninstall = Assert-Installed $startup
        if ((Get-FileHash $settings).Hash -ne $saved) { throw 'Preferences changed on update' }
        Write-Host "PASS per-user setup $version, files, notices, shortcut, upgrade=$upgrade, startup=$startup"
        & $exe --self-test | Out-Host
        if ($LASTEXITCODE -ne 0) { throw "Installed self-test exited with $LASTEXITCODE" }
        if (!$upgrade -and !$startup) {
            Test-RunningCopy $uninstall
            Set-LoginChoice $true
        }
        Invoke-Setup $uninstall ''
        Assert-Clean
        Write-Host "PASS uninstall after upgrade=$upgrade, startup=$startup. Files, shortcut, settings and entries absent."
    }
}
