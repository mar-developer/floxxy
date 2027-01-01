# Inspect the actual shipped PE. The runner has redistributables installed,
# so launching it here alone cannot establish that the app is self-contained.
param([string]$Executable = 'target\pc\Floxxy.exe')
$ErrorActionPreference = 'Stop'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$dumpbin = & $vswhere -latest -products '*' -find 'VC\Tools\MSVC\**\bin\Hostx64\x64\dumpbin.exe' |
    Select-Object -First 1
if (!$dumpbin) { throw 'MSVC dumpbin was not found' }
$lines = & $dumpbin /nologo /imports $Executable
if ($LASTEXITCODE -ne 0) { throw "dumpbin failed with $LASTEXITCODE" }

# Deliberately explicit. A new dependency must be checked against Windows 10
# and 11 before it is added, even if present in System32 on the build machine.
$inbox = @(
    'advapi32.dll', 'api-ms-win-core-synch-l1-2-0.dll', 'api-ms-win-core-winrt-l1-1-0.dll',
    'bcrypt.dll', 'bcryptprimitives.dll', 'combase.dll', 'comctl32.dll', 'd2d1.dll',
    'dbghelp.dll', 'dwmapi.dll', 'dwrite.dll', 'gdi32.dll', 'kernel32.dll', 'ntdll.dll',
    'ole32.dll', 'oleaut32.dll', 'shell32.dll', 'user32.dll', 'userenv.dll', 'ws2_32.dll'
)
$imports = @($lines | ForEach-Object { $_.Trim() } | Where-Object { $_ -match '\.dll$' } | Sort-Object -Unique)
Write-Host "Floxxy.exe imports: $($imports -join ', ')"
if ($imports -notcontains 'kernel32.dll' -or $imports -notcontains 'user32.dll') {
    throw 'Incomplete MSVC import report'
}
$unexpected = @($imports | Where-Object { $_ -notin $inbox })
if ($unexpected) { throw "Non-system or unreviewed DLL imports: $($unexpected -join ', ')" }
