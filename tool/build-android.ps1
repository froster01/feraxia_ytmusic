# Builds the Android libraries and writes the archive that `android/CMakeLists.txt`
# unpacks. Run this while working on the plugin; CMake only reaches for a
# release when there is no archive here, so a local build is never silently
# replaced by a published one.
#
#   ./tool/build-android.ps1                 # arm64 only, which is what ships
#   ./tool/build-android.ps1 -All            # every ABI, for an emulator
[CmdletBinding()]
param(
    # x86_64 is for the emulator and armeabi-v7a for phones older than the ones
    # this app supports. Neither ships in the release APK.
    [switch]$All,
    [string]$Ndk = $env:ANDROID_NDK_HOME
)

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent

if (-not $Ndk) {
    $sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { "$env:LOCALAPPDATA\Android\Sdk" }
    $found = Get-ChildItem "$sdk\ndk" -Directory -ErrorAction SilentlyContinue |
        Sort-Object Name -Descending | Select-Object -First 1
    if (-not $found) { throw "No Android NDK found. Set ANDROID_NDK_HOME." }
    $Ndk = $found.FullName
}
$env:ANDROID_NDK_HOME = $Ndk
Write-Host "NDK: $Ndk"

$targets = if ($All) { @('arm64-v8a', 'armeabi-v7a', 'x86_64') } else { @('arm64-v8a') }
$version = (Select-String -Path "$root\pubspec.yaml" -Pattern '^version:\s*(.+)$').Matches[0].Groups[1].Value.Trim()
$libs = "$root\android\src\main\jniLibs"

# cargo and tar report progress on stderr, which `Stop` would treat as a
# failure. Their exit codes are what say whether they worked.
function Invoke-Native {
    param([string]$Command, [string[]]$Arguments, [string]$What)
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try { & $Command @Arguments 2>&1 | ForEach-Object { "$_" } }
    finally { $ErrorActionPreference = $previous }
    if ($LASTEXITCODE -ne 0) { throw "$What failed with $LASTEXITCODE" }
}

Push-Location "$root\rust"
try {
    $arguments = @('ndk', '--platform', '26')
    foreach ($target in $targets) { $arguments += @('-t', $target) }
    $arguments += @('-o', $libs, 'build', '--release')
    Invoke-Native cargo $arguments 'cargo ndk'
}
finally { Pop-Location }

$archive = "$root\android\feraxia_ytmusic-v$version.tar.gz"
if (Test-Path $archive) { Remove-Item $archive }
# The same layout the release asset has: ABI directories at the root.
Invoke-Native tar @('-czf', $archive, '-C', $libs, '.') 'tar'

Write-Host ""
Write-Host "Wrote $archive"
Get-ChildItem $libs -Recurse -Filter '*.so' | ForEach-Object {
    "{0,8:N2} MB  {1}" -f ($_.Length / 1MB), $_.Directory.Name
}
