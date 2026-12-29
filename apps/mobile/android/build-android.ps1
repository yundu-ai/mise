<#
.SYNOPSIS
  Build the Mise Android debug APK (arm64-v8a) and optionally install/launch it.

.DESCRIPTION
  1. From the repo root: cargo ndk -t arm64-v8a build -p mise-mobile-ffi --release --target aarch64-linux-android
     producing target/aarch64-linux-android/release/libmise_mobile_ffi.a
  2. In this folder: gradlew :app:assembleDebug producing app/build/outputs/apk/debug/app-debug.apk
  3. With -Install: adb install -r the APK and start com.mise.app/.MiseActivity

  Requires ANDROID_HOME (or sdk.dir= in local.properties), ANDROID_NDK_HOME (or newest under ANDROID_HOME/ndk),
  and JAVA_HOME (or java on PATH). Keep this file ASCII-only for Windows PowerShell 5.1 compatibility.
#>
param(
    [switch]$SkipRust,
    [switch]$Install,
    [string]$Serial = ""
)

$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$repoRoot = (Resolve-Path (Join-Path $here "..\..\..")).Path

$sdk = $env:ANDROID_HOME
if (-not $sdk) {
    $localProps = Join-Path $here "local.properties"
    if (Test-Path $localProps) {
        $m = Select-String -Path $localProps -Pattern '^sdk\.dir=(.+)$' | Select-Object -First 1
        if ($m) { $sdk = $m.Matches[0].Groups[1].Value.Trim() }
    }
}
if (-not $sdk) { throw "Android SDK not found: set ANDROID_HOME or create local.properties with sdk.dir=..." }
$sdk = $sdk -replace '/', '\'

$ndk = $env:ANDROID_NDK_HOME
if (-not $ndk) {
    $ndkDir = Get-ChildItem (Join-Path $sdk 'ndk') -Directory -ErrorAction SilentlyContinue | Sort-Object Name | Select-Object -Last 1
    if ($ndkDir) { $ndk = $ndkDir.FullName }
}
if (-not $ndk) { throw "Android NDK not found: install ndk;27.2.12479018 with sdkmanager." }

if ($env:JAVA_HOME) {
    $env:Path = "$($env:JAVA_HOME)\bin;" + $env:Path
} elseif (-not (Get-Command java -ErrorAction SilentlyContinue)) {
    throw "Java not found: set JAVA_HOME or put java on PATH."
}
$env:ANDROID_HOME = $sdk
$env:ANDROID_SDK_ROOT = $sdk
$env:ANDROID_NDK_HOME = $ndk
$env:ANDROID_NDK_ROOT = $ndk
$env:Path = "$sdk\platform-tools;$sdk\cmdline-tools\latest\bin;" + $env:Path

if (-not $SkipRust) {
    Write-Host "[1/2] cargo ndk build mise-mobile-ffi (arm64-v8a, NDK: $ndk)"
    Push-Location $repoRoot
    try {
        & cargo ndk -t arm64-v8a build -p mise-mobile-ffi --release --target aarch64-linux-android
        if ($LASTEXITCODE -ne 0) { throw "cargo ndk build failed" }
    } finally { Pop-Location }
}

Write-Host "[2/2] Gradle :app:assembleDebug"
$gradlew = Join-Path $here 'gradlew.bat'
if (-not (Test-Path $gradlew)) { throw "gradlew.bat missing; run 'gradle wrapper --gradle-version 8.9' in $here." }
if (-not (Test-Path $env:USERPROFILE\.gradle\wrapper\dists\gradle-8.9-bin)) {
    Write-Host "Gradle 8.9 wrapper distribution will be downloaded on first run."
}
Push-Location $here
try {
    & $gradlew :app:assembleDebug --no-daemon --console=plain
    if ($LASTEXITCODE -ne 0) { throw "Gradle build failed (exit $LASTEXITCODE)" }
} finally { Pop-Location }

$apk = Join-Path $here 'app\build\outputs\apk\debug\app-debug.apk'
if (-not (Test-Path $apk)) { throw "APK missing: $apk" }
Write-Host "APK: $apk"

if ($Install) {
    $adbArgs = @()
    if ($Serial) { $adbArgs += @('-s', $Serial) }
    & adb @adbArgs install -r $apk
    if ($LASTEXITCODE -ne 0) { throw "adb install failed (exit $LASTEXITCODE)" }
    & adb @adbArgs shell am start -n com.mise.app/.MiseActivity
    if ($LASTEXITCODE -ne 0) { throw "am start failed (exit $LASTEXITCODE)" }
}
