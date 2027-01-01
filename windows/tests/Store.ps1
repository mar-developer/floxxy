# Windows PowerShell 5.1 for the inbox Appx module. Disposable hosted runners only.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Requires a GitHub-hosted Windows runner'
}
$name = 'Placeholder.Floxxy'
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

function Install-Free {
    Invoke-Program $setup '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /TASKS=startup'
    $null = New-Item (Split-Path $prefs) -ItemType Directory -Force
    Set-Content $prefs "size=large`nvolume=25`nstartup=true" -Encoding Ascii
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
        Write-Host 'Windows App Certification Kit absent. Run it on a Windows PC before submission.'
        return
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
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=Placeholder' -HashAlgorithm SHA256 `
    -CertStoreLocation Cert:\CurrentUser\My -KeyExportPolicy NonExportable -NotAfter (Get-Date).AddHours(2)
try {
    $trusted = [Security.Cryptography.X509Certificates.X509Store]::new('TrustedPeople','LocalMachine')
    $trusted.Open('ReadWrite')
    try { $trusted.Add([Security.Cryptography.X509Certificates.X509Certificate2]::new($cert.RawData)) }
    finally { $trusted.Close() }

    $test = Install-Store 'store-tests'
    Invoke-Program (Join-Path $test.InstallLocation 'Floxxy.exe') '--self-test'
    Write-Host 'PASS installed self-test in the instrumented MSIX'
    Remove-Store

    Install-Free
    $saved = (Get-FileHash $prefs).Hash
    $app = Install-Store 'store'
    $exe = Join-Path $app.InstallLocation 'Floxxy.exe'
    Invoke-Program $exe '--self-test' 1
    Invoke-Program $exe '--test-output test' 1
    & .\target\Desktop.exe $exe store $free $app.PackageFullName
    if ($LASTEXITCODE) { throw 'Store desktop test failed' }
    Assert-Free
    Write-Host 'PASS both mutex orders, imported settings and intact free Run key'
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
    Remove-Item "Cert:\LocalMachine\TrustedPeople\$($cert.Thumbprint)" -ErrorAction SilentlyContinue
    Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" -DeleteKey
    Remove-Item "$env:RUNNER_TEMP\signed.msix" -Force -ErrorAction SilentlyContinue
    Remove-Store
    if (Test-Path $uninstall) { Remove-Free }
}
