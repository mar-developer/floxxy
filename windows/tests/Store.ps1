# Windows PowerShell 5.1 for the inbox Appx module. Disposable hosted runners only.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Requires a GitHub-hosted Windows runner'
}
$name = $env:PACKAGE_NAME
if (!$name -or !$env:PUBLISHER -or !$env:PUBLISHER_DISPLAY_NAME) { throw 'Missing Store identity' }
$sign = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" |
    Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
$setup = 'target\installer\Floxxy-Setup-x64.exe'
$free = Join-Path $env:LOCALAPPDATA 'Programs\Floxxy\Floxxy.exe'
$prefs = Join-Path $env:LOCALAPPDATA 'Floxxy\settings.txt'
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$uninstall = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Floxxy_is1'
$unsigned = 'target\store\Floxxy-x64.msix'
$hash = (Get-FileHash $unsigned).Hash

function Invoke-Program($file, $arguments, $expected = 0) {
    $process = Start-Process -FilePath $file -ArgumentList $arguments -PassThru
    if (!$process.WaitForExit(60000)) { $process.Kill(); throw "$file timed out" }
    if ($process.ExitCode -ne $expected) { throw "$file $arguments exited with $($process.ExitCode)" }
}

function Install-Free($installer = $setup) {
    Invoke-Program $installer '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS=startup'
    $null = New-Item (Split-Path $prefs) -ItemType Directory -Force
    Set-Content $prefs "chicken=1`nsize=large`nvolume=25`nstartup=true" -Encoding Ascii
}

function Remove-Free {
    $command = (Get-ItemProperty $uninstall).UninstallString.Trim('"')
    Invoke-Program $command '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
    if ((Test-Path $free) -or (Test-Path $prefs)) { throw 'Free uninstall failed' }
}

function Assert-Free {
    if ((Get-ItemProperty $run).Floxxy -ne ('"' + $free + '"') -or
        (Get-FileHash $prefs).Hash -ne $saved) { throw 'Free startup or settings changed' }
    Invoke-Program $free '--self-test'
}

function Remove-Store {
    Get-AppxPackage -Name $name | Remove-AppxPackage
    if (Get-AppxPackage -Name $name) { throw 'MSIX still registered' }
}

function Install-Store($folder) {
    $copy = Join-Path $env:RUNNER_TEMP 'signed.msix'
    Copy-Item "target\$folder\Floxxy-x64.msix" $copy -Force
    & $sign sign /fd SHA256 /sha1 $cert.Thumbprint $copy | Out-Host
    if ($LASTEXITCODE) { throw 'Signing failed' }
    Add-AppxPackage -Path $copy
    $app = Get-AppxPackage -Name $name
    if (!$app -or $app.Version -ne '1.0.0.0' -or $app.Architecture -ne 'X64') {
        throw "Wrong package $($app.PackageFullName)"
    }
    $manifest = Get-AppxPackageManifest -Package $app.PackageFullName
    if ($app.Publisher -ne $env:PUBLISHER -or
        $manifest.Package.Properties.PublisherDisplayName -ne $env:PUBLISHER_DISPLAY_NAME) {
        throw 'Installed publisher does not match the build settings'
    }
    Write-Host "Installed $($app.PackageFullName)"
    foreach ($file in Get-ChildItem "target\$folder\layout" -File -Recurse) {
        $relative = $file.FullName.Substring((Resolve-Path "target\$folder\layout").Path.Length + 1)
        if ((Get-FileHash (Join-Path $app.InstallLocation $relative)).Hash -ne (Get-FileHash $file.FullName).Hash) {
            throw "Unexpected installed file $relative"
        }
    }
    return $app
}

function Test-Certification {
    $kit = "${env:ProgramFiles(x86)}\Windows Kits\10\App Certification Kit\appcert.exe"
    if (!(Test-Path $kit)) {
        throw 'The Windows App Certification Kit is required on the runner'
    }
    $report = "$PWD\windows-results\certification.xml"
    # Desktop Bridge validation needs the archive for program inventory.
    # Let the kit do its own deployment after both uninstall tests.
    Push-Location (Split-Path $kit)
    try {
        & $kit reset | Out-Host
        if ($LASTEXITCODE) { throw 'appcert reset failed' }
        & $kit test -appxpackagepath "$env:RUNNER_TEMP\signed.msix" -reportoutputpath $report | Out-Host
        $exitCode = $LASTEXITCODE
    } finally { Pop-Location }
    [xml]$results = Get-Content -LiteralPath $report -Raw
    foreach ($test in $results.SelectNodes('//TEST[RESULT="FAIL"]')) {
        Write-Host $test.NAME $test.MESSAGES.MESSAGE.TEXT
    }
    if ($exitCode -or $results.REPORT.OVERALL_RESULT -ne 'PASS') {
        throw "Certification failed with $exitCode. See certification.xml in store-desktop."
    }
    Write-Host "PASS Windows App Certification Kit $($results.REPORT.VERSION)"
}

if ((Get-AppxPackage -Name $name) -or (Test-Path $free) -or (Test-Path $prefs)) {
    throw 'Expected a clean profile'
}
# No PFX. SignTool uses a non-exportable key in the runner's own user store.
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $env:PUBLISHER -HashAlgorithm SHA256 `
    -CertStoreLocation Cert:\CurrentUser\My -KeyExportPolicy NonExportable -NotAfter (Get-Date).AddHours(2)
try {
    $trusted = [Security.Cryptography.X509Certificates.X509Store]::new('TrustedPeople','LocalMachine')
    $trusted.Open('ReadWrite')
    try { $trusted.Add([Security.Cryptography.X509Certificates.X509Certificate2]::new($cert.RawData)) }
    finally { $trusted.Close() }

    $test = Install-Store 'store-tests'
    Invoke-Program (Join-Path $test.InstallLocation 'Floxxy.exe') '--self-test'
    Write-Host 'PASS installed self-test in the instrumented MSIX'

    # Force the atomic settings write to fail, then check that the app opens
    # with defaults and leaves no completed import behind.
    $local = Join-Path $env:LOCALAPPDATA "Packages\$($test.PackageFamilyName)\LocalState"
    $null = New-Item "$local\settings.tmp" -ItemType Directory -Force
    & .\target\Desktop.exe "$($test.InstallLocation)\Floxxy.exe" store-blocked $free $test.PackageFullName
    if ($LASTEXITCODE -or (Test-Path "$local\settings.txt")) { throw 'Failed import blocked launch or marked it complete' }
    Remove-Item "$local\settings.tmp"
    Remove-Store

    Install-Free
    Add-Content $prefs 'screenshots=true' -Encoding Ascii
    $saved = (Get-FileHash $prefs).Hash
    $app = Install-Store 'store'
    $exe = Join-Path $app.InstallLocation 'Floxxy.exe'

    # A first launch with the installed free app closed must still import.
    & .\target\Desktop.exe $exe store-import $free $app.PackageFullName
    if ($LASTEXITCODE) { throw 'Failed first launch with the free app closed' }
    # The host accepts WM_CLOSE immediately but takes three seconds to exit.
    $slow = "$PWD\target\Floxxy.exe"
    & "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /platform:x64 "/out:$slow" /reference:System.Windows.Forms.dll windows\tests\SlowExit.cs
    if ($LASTEXITCODE) { throw 'Failed to compile the slow host' }
    & .\target\Desktop.exe $exe store-slow-exit $slow $app.PackageFullName
    if ($LASTEXITCODE) { throw 'Store failed to take over after a slow exit' }
    Assert-Free
    Remove-Free
    Remove-Store

    foreach ($source in '.', 'target\previous', 'target\released') {
        Write-Host "Testing takeover from $source"
        Install-Free (Join-Path $source $setup)
        $built = Join-Path $source 'target\pc\Floxxy.exe'
        if ((Get-FileHash $free).Hash -ne (Get-FileHash $built).Hash) { throw 'Wrong installed free build' }
        Set-Content $prefs @('chicken=0','size=medium','volume=25','startup=true') -Encoding Ascii
        $app = Install-Store 'store'
        $exe = Join-Path $app.InstallLocation 'Floxxy.exe'
        $storeFile = Join-Path $env:LOCALAPPDATA "Packages\$($app.PackageFamilyName)\LocalState\settings.txt"
        if (Test-Path $storeFile) { throw 'Stale Store profile before takeover' }
        if ($source -eq '.') {
            # A matching host and mutex but unrecognised executable must
            # reopen its picker without being closed or sealing the import.
            Copy-Item $free target\pc\Other.exe
            & .\target\Desktop.exe $exe store-fallback "$PWD\target\pc\Other.exe" $app.PackageFullName
            if ($LASTEXITCODE -or (Test-Path $storeFile)) { throw 'Fallback closed the host or imported too soon' }
        }
        & .\target\Desktop.exe $exe store-takeover $free $app.PackageFullName
        if ($LASTEXITCODE) { throw "Takeover failed for $source" }
        $choices = Get-Content $prefs
        if ($choices -notcontains 'chicken=1' -or $choices -notcontains 'size=large') {
            throw 'Wrong free settings after normal quit'
        }
        $saved = (Get-FileHash $prefs).Hash
        Assert-Free
        Remove-Free
        & .\target\Desktop.exe $exe store-migrated $free $app.PackageFullName
        if ($LASTEXITCODE) { throw "Lost imported choices after uninstalling $source" }
        Write-Host "PASS takeover and Rusty and Large after uninstalling $source"
        if ($source -ne 'target\released') { Remove-Store }
    }
    Invoke-Program $exe '--self-test' 1
    Invoke-Program $exe '--test-output test' 1

    Install-Free
    $saved = (Get-FileHash $prefs).Hash
    & .\target\Desktop.exe $exe store $free $app.PackageFullName
    if ($LASTEXITCODE) { throw 'Store desktop test failed' }
    Assert-Free
    Write-Host 'PASS free launch yielded to Store, intact free settings and Run key'
    Remove-Free
    & .\target\Desktop.exe $exe store-alone $free $app.PackageFullName
    if ($LASTEXITCODE) { throw 'Store failed after free uninstall' }
    Write-Host 'PASS Store settings survived free uninstall'

    Install-Free
    $saved = (Get-FileHash $prefs).Hash
    Remove-Store
    Assert-Free
    Write-Host 'PASS free copy survived MSIX uninstall'
    Remove-Free
    Test-Certification
    if ((Get-FileHash $unsigned).Hash -ne $hash) { throw 'Unsigned MSIX changed' }
} finally {
    try {
        $trustPath = "Cert:\LocalMachine\TrustedPeople\$($cert.Thumbprint)"
        if (Test-Path $trustPath) { Remove-Item $trustPath }
    } finally {
        Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" -DeleteKey
    }
    Remove-Item "$env:RUNNER_TEMP\signed.msix" -Force -ErrorAction SilentlyContinue
    Remove-Store
    if (Test-Path $uninstall) { Remove-Free }
}
