# Builds, signs and publishes a launcher update (specs/008-launcher-self-update contracts/release-script.md).
# Run on the dev machine: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Version 0.3.0 ...
param(
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$MinSupported,
    [Parameter(Mandatory = $true)][string]$NotesFile,
    [string]$Rpm = "",
    [string]$Key = "$HOME\.polym\updater.key",
    [string]$Server = "local",
    [string]$RemoteDir = "/disk/polym/release/launcher",
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$ssh = "$env:WINDIR\System32\OpenSSH\ssh.exe"
$scp = "$env:WINDIR\System32\OpenSSH\scp.exe"

function Fail([string]$msg) { Write-Host "LỖI: $msg" -ForegroundColor Red; exit 1 }
function Check([string]$what) { if ($LASTEXITCODE -ne 0) { Fail "$what (mã $LASTEXITCODE)" } }

Push-Location $root
try {
    # 1. Preconditions
    $cargo = Get-Content -Raw -Encoding UTF8 "Cargo.toml"
    if ($cargo -notmatch '(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"') { Fail "không đọc được version của workspace" }
    if ($Matches[1] -ne $Version) { Fail "Cargo.toml có version $($Matches[1]), không phải $Version" }
    $dirty = git status --porcelain --untracked-files=no
    if ($dirty) { Fail "cây git chưa sạch, hãy commit trước khi phát hành" }
    if (-not (Test-Path $Key)) { Fail "không thấy khoá ký $Key" }
    if (-not (Test-Path $NotesFile)) { Fail "không thấy file ghi chú $NotesFile" }
    if ($Rpm -and -not (Test-Path $Rpm)) { Fail "không thấy gói RPM $Rpm" }

    $meta = cargo metadata --format-version 1 --no-deps | ConvertFrom-Json
    Check "cargo metadata"
    $bundle = Join-Path $meta.target_directory "release-launcher\bundle\nsis"
    $exe = Join-Path $bundle "Polym_${Version}_x64-setup.exe"
    $tmp = Join-Path $env:TEMP "polym-release-$Version"
    New-Item -ItemType Directory -Force $tmp | Out-Null
    $config = Join-Path $tmp "updater.conf.json"
    [IO.File]::WriteAllText($config, '{"bundle":{"createUpdaterArtifacts":true}}')

    # 2-3. Build and sign; the key password lives only in this process's environment.
    $secure = Read-Host "Mật khẩu khoá ký" -AsSecureString
    $bstr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
    try {
        $env:TAURI_SIGNING_PRIVATE_KEY = (Resolve-Path $Key).Path
        $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($bstr)
        npm.cmd --prefix launcher run tauri build -- --bundles nsis --config $config -- --profile release-launcher
        Check "build"
    } finally {
        Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY -ErrorAction SilentlyContinue
        Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue
        [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($bstr)
    }
    if (-not (Test-Path "$exe.sig")) { Fail "build không sinh chữ ký $exe.sig" }

    # 4. Manifest, generated and checked by the launcher's own code.
    $manifest = Join-Path $tmp "manifest.json"
    $args4 = @("run", "-q", "-p", "polym-core", "--example", "release_manifest", "--",
        "--version", $Version, "--min", $MinSupported, "--notes", (Resolve-Path $NotesFile).Path,
        "--exe", $exe, "--sig", "$exe.sig", "--out", $manifest)
    if ($Rpm) { $args4 += @("--rpm-name", (Split-Path -Leaf $Rpm)) }
    & cargo @args4
    Check "manifest hoặc chữ ký không hợp lệ"

    $size = "{0:N2} MiB" -f ((Get-Item $exe).Length / 1MB)
    Write-Host "Bộ cài: $exe ($size)"
    Get-Content -Encoding UTF8 $manifest | Write-Host

    # 5.
    if ($DryRun) { Write-Host "Chạy thử: không chép gì lên server."; exit 0 }

    # 6. Publish: packages first, then the manifest under a temporary name and a rename.
    $stamp = Get-Date -Format "yyyyMMdd-HHmmss"
    & $ssh -o BatchMode=yes $Server "cd $RemoteDir && if [ -f manifest.json ]; then cp manifest.json manifest.$stamp.json; fi"
    Check "giữ manifest cũ"
    $files = @($exe)
    if ($Rpm) { $files += (Resolve-Path $Rpm).Path }
    foreach ($f in $files) {
        & $scp -o BatchMode=yes $f "${Server}:$RemoteDir/"
        Check "chép $f"
    }
    & $scp -o BatchMode=yes $manifest "${Server}:$RemoteDir/.manifest.json.tmp"
    Check "chép manifest"
    # Samba refuses to run an exe without the execute bit, which breaks the R:\launcher recovery path.
    $names = ($files | ForEach-Object { "'" + (Split-Path $_ -Leaf) + "'" }) -join " "
    & $ssh -o BatchMode=yes $Server "cd $RemoteDir && chmod 755 $names && chmod 644 .manifest.json.tmp && mv .manifest.json.tmp manifest.json"
    Check "đổi tên manifest"

    foreach ($f in $files + @($manifest)) {
        $name = Split-Path -Leaf $f
        $local = (Get-FileHash -Algorithm SHA256 $f).Hash.ToLower()
        $remote = (& $ssh -o BatchMode=yes $Server "sha256sum '$RemoteDir/$name'").Split(" ")[0]
        if ($local -ne $remote) { Fail "$name trên server khác bản cục bộ" }
    }

    # 7.
    Write-Host "Đã phát hành $Version (tối thiểu $MinSupported), bộ cài $size."
    if ($Rpm) { Write-Host "RPM: $(Split-Path -Leaf $Rpm)" }
    Write-Host "Rollback: ssh $Server 'cd $RemoteDir && cp manifest.$stamp.json manifest.json'"
    Write-Host "(Chỉ có manifest cũ nếu server đã có manifest trước đó.)"
} finally {
    Pop-Location
}
