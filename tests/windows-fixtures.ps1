# Run from the repository root in PowerShell. No elevation required.
$ErrorActionPreference = 'Stop'
$root = Join-Path (Get-Location).Path ('galaxy-check-' + [guid]::NewGuid().ToString('N'))
$denied = Join-Path $root 'denied'
$loop = Join-Path $root 'cycle'
$entry = Join-Path $root 'one.txt'
New-Item -ItemType Directory -Path $root | Out-Null
try {
    New-Item -ItemType Directory -Path $denied | Out-Null
    New-Item -ItemType File -Path $entry | Out-Null
    New-Item -ItemType Junction -Path $loop -Target $root | Out-Null
    $original = Get-Acl -LiteralPath $denied
    $acl = Get-Acl -LiteralPath $denied
    $who = [System.Security.Principal.WindowsIdentity]::GetCurrent().User
    $acl.AddAccessRule([System.Security.AccessControl.FileSystemAccessRule]::new($who,'ListDirectory','Deny'))
    Set-Acl -LiteralPath $denied -AclObject $acl
    $env:GALAXY_JUNCTION_TEST = $root
    $env:GALAXY_PERMISSION_TEST = $root
    cargo test --release --locked -- --include-ignored
    if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
} finally {
    $env:GALAXY_JUNCTION_TEST = $null
    $env:GALAXY_PERMISSION_TEST = $null
    if ($original) { Set-Acl -LiteralPath $denied -AclObject $original }
    if ((Get-Item -LiteralPath $loop -ErrorAction SilentlyContinue).LinkType -eq 'Junction') {
        [System.IO.Directory]::Delete($loop)
    }
    if (Test-Path -LiteralPath $entry) { Remove-Item -LiteralPath $entry }
    if (Test-Path -LiteralPath $denied) { [System.IO.Directory]::Delete($denied) }
    [System.IO.Directory]::Delete($root)
}
