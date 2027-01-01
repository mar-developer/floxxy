# From the repository root in PowerShell 7. Supply Partner Center's Product identity values.
param(
    [Parameter(Mandatory)][string]$PackageName,
    [Parameter(Mandatory)][string]$Publisher,
    [Parameter(Mandatory)][string]$PublisherDisplayName,
    [switch]$Instrumented
)
$ErrorActionPreference = 'Stop'
$features = 'store'
$output = 'target\store'
if ($Instrumented) {
    if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Instrumentation is for CI only' }
    $features = 'store,desktop-tests'
    $output = 'target\store-tests'
}
$target = 'x86_64-pc-windows-msvc'
# Cargo's encoded form preserves spaces in the checkout and profile paths.
# Set the highest-priority flags here, including for builds outside CI.
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
try {
    $env:CARGO_ENCODED_RUSTFLAGS = @(
        '-C', 'target-feature=+crt-static',
        "--remap-path-prefix=$env:USERPROFILE=/build",
        "--remap-path-prefix=$PWD=/src"
    ) -join [char]31
    cargo build --release --locked -p floxxy-windows --target $target --features $features
    if ($LASTEXITCODE) { throw 'Store build failed' }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
}
python windows/notices.py
if ($LASTEXITCODE) { throw 'Missing licence notices' }

$kit = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
    Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty DirectoryName
if (!$kit) { throw 'Install the Windows SDK with MakeAppx and MakePri' }
$stage = Join-Path $PWD "$output\layout"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
$assets = (New-Item "$stage\Assets" -ItemType Directory -Force).FullName
Copy-Item "target\$target\release\floxxy-windows.exe" "$stage\Floxxy.exe"
& "$PSScriptRoot\..\tests\Imports.ps1" -Executable "$stage\Floxxy.exe"
python "$PSScriptRoot\check_binary.py" "$stage\Floxxy.exe"
if ($LASTEXITCODE) { throw 'Store executable check failed' }
Copy-Item LICENSE, LICENSE-ART.md, sounds\*.wav $stage
Copy-Item target\notices "$stage\Notices" -Recurse
Copy-Item art\icon\windows\Store\*.png $assets
# Ruby's sky background works on both themes. Index both unplated variants.
foreach ($logo in Get-ChildItem "$assets\AppList.targetsize-*.png") {
    foreach ($theme in 'unplated', 'lightunplated') {
        Copy-Item $logo.FullName "$assets\$($logo.BaseName)_altform-$theme.png"
    }
}

[xml]$xml = Get-Content "$PSScriptRoot\AppxManifest.xml" -Raw
$xml.Package.Identity.Name = $PackageName
$xml.Package.Identity.Publisher = $Publisher
$xml.Package.Properties.PublisherDisplayName = $PublisherDisplayName
$version = (Get-Item "$stage\Floxxy.exe").VersionInfo.ProductVersion
if ($version -notmatch '^[1-9]\d*\.\d+\.\d+$') { throw "Bad Store version $version" }
$xml.Package.Identity.Version = "$version.0"
$xml.Save("$stage\AppxManifest.xml")

$config = Join-Path $PWD "$output\priconfig.xml"
& "$kit\makepri.exe" createconfig /cf $config /dq en-US /o
if ($LASTEXITCODE) { throw 'MakePri createconfig failed' }
# Keep every scale in this one package.
[xml]$pri = Get-Content $config -Raw
foreach ($node in $pri.SelectNodes('//packaging')) { $null = $node.ParentNode.RemoveChild($node) }
$pri.Save($config)
& "$kit\makepri.exe" new /pr $stage /cf $config /of "$stage\resources.pri" /o
if ($LASTEXITCODE) { throw 'MakePri new failed' }
& "$kit\makeappx.exe" pack /d $stage /p "$output\Floxxy-x64.msix" /o /h SHA256
if ($LASTEXITCODE) { throw 'MakeAppx pack failed' }
