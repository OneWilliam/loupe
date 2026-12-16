$ErrorActionPreference = 'Stop'
$version = (Get-Content windows/VERSION -Raw).Trim().TrimStart('v')
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid release version' }
$compiler = Join-Path $env:RUNNER_TEMP 'inno-6.7.4.exe'
$tools = Join-Path $env:RUNNER_TEMP 'InnoSetup'
Invoke-WebRequest -Uri 'https://github.com/jrsoftware/issrc/releases/download/is-6_7_4/innosetup-6.7.4.exe' -OutFile $compiler
if ((Get-FileHash $compiler).Hash -ne 'a549929319f9120716677c685535ca4671e4b937b5fdc87e2585f32d8eb30e8c') {
    throw 'Inno Setup checksum mismatch'
}
$install = Start-Process -FilePath $compiler -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', ('/DIR="' + $tools + '"')) -WindowStyle Hidden -Wait -PassThru
if ($install.ExitCode) { throw "Inno Setup installation failed: $($install.ExitCode)" }
& (Join-Path $tools 'ISCC.exe') "/DLoupeVersion=$version" windows/Loupe.iss
if ($LASTEXITCODE) { throw 'Inno Setup compilation failed' }

# Exercise the actual installer in the disposable runner's user profile.
$test = Join-Path $env:RUNNER_TEMP 'Loupe Install Test'
$setup = Start-Process -FilePath (Resolve-Path dist/Loupe-Setup-x64.exe).Path -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', ('/DIR="' + $test + '"')) -WindowStyle Hidden -Wait -PassThru
if ($setup.ExitCode -or (Get-FileHash (Join-Path $test 'Loupe.exe')).Hash -ne (Get-FileHash dist/Loupe.exe).Hash) {
    throw 'The installer did not reproduce the verified executable'
}
$uninstall = Start-Process -FilePath (Join-Path $test 'unins000.exe') -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART' -WindowStyle Hidden -Wait -PassThru
if ($uninstall.ExitCode -or (Test-Path (Join-Path $test 'Loupe.exe'))) { throw 'Uninstall test failed' }
$hash = (Get-FileHash dist/Loupe-Setup-x64.exe).Hash.ToLowerInvariant()
"$hash  Loupe-Setup-x64.exe" | Add-Content dist/SHA256SUMS.txt -Encoding ascii
