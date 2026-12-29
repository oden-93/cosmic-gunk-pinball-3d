# Builds the game and puts a "Cosmic Gunk Pinball 3D" icon on the desktop.
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
cargo build --release --manifest-path "$root\Cargo.toml"
if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force $dist | Out-Null
$exe = Join-Path $dist 'CosmicGunkPinball3D.exe'
# A running game locks its file, but Windows still allows renaming it, so move it aside instead of failing.
Get-ChildItem $dist -Filter 'old-*.exe' | ForEach-Object { try { Remove-Item $_.FullName -ErrorAction Stop } catch {} }
if (Test-Path $exe) { Rename-Item $exe ("old-{0}.exe" -f (Get-Date -Format yyyyMMddHHmmss)) }
Copy-Item "$root\target\release\cosmic-gunk-pinball-3d.exe" $exe -Force
# A new name per version stops Windows from showing a cached older icon.
$version = (Select-String -Path "$root\Cargo.toml" -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
Get-ChildItem $dist -Filter 'icon*.ico' | Remove-Item
$ico = Join-Path $dist "icon-$version.ico"
Copy-Item "$root\assets\icon.ico" $ico
$lnk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Cosmic Gunk Pinball 3D.lnk'
$s = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
$s.TargetPath = $exe
$s.WorkingDirectory = $dist
$s.IconLocation = $ico
$s.Description = 'Cosmic Gunk Pinball 3D'
$s.Save()
Write-Output "Installed: $lnk"
