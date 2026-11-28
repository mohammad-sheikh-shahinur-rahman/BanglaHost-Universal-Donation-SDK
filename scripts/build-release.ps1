$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$Dist = Join-Path $Root "dist"
if (Test-Path $Dist) { Remove-Item $Dist -Recurse -Force }
New-Item -ItemType Directory -Path "$Dist\native\x64" -Force | Out-Null
New-Item -ItemType Directory -Path "$Dist\native\include" -Force | Out-Null
New-Item -ItemType Directory -Path "$Dist\nuget" -Force | Out-Null
New-Item -ItemType Directory -Path "$Dist\samples\wpf" -Force | Out-Null
New-Item -ItemType Directory -Path "$Dist\config" -Force | Out-Null

Write-Host "==> Running Rust tests & Release build..."
Push-Location (Join-Path $Root "sdk\rust")
cargo test --offline --workspace
if ($LASTEXITCODE -ne 0) { throw "Rust tests failed." }
cargo build --offline --workspace --release
if ($LASTEXITCODE -ne 0) { throw "Rust release build failed." }
Pop-Location

Copy-Item "$Root\sdk\rust\target\release\banglahost_donation_ffi.dll" "$Dist\native\x64\"
Copy-Item "$Root\sdk\rust\target\release\banglahost_donation_ffi.dll.lib" "$Dist\native\x64\" -ErrorAction SilentlyContinue
Copy-Item "$Root\sdk\rust\target\release\banglahost-sample-rust.exe" "$Dist\samples\"
Copy-Item "$Root\sdk\rust\banglahost-donation-ffi\include\banglahost_donation.h" "$Dist\native\include\"

Write-Host "==> Running .NET tests, packing NuGet packages & publishing sample..."
Push-Location (Join-Path $Root "sdk\dotnet")
dotnet test BanglaHost.Donation.slnx -c Release
if ($LASTEXITCODE -ne 0) { throw ".NET tests failed." }
dotnet pack BanglaHost.Donation.Core\BanglaHost.Donation.Core.csproj -c Release --no-build -o "$Dist\nuget"
if ($LASTEXITCODE -ne 0) { throw "Core pack failed." }
dotnet pack BanglaHost.Donation.Wpf\BanglaHost.Donation.Wpf.csproj -c Release --no-build -o "$Dist\nuget"
if ($LASTEXITCODE -ne 0) { throw "WPF pack failed." }
dotnet build BanglaHost.SampleHost.Wpf\BanglaHost.SampleHost.Wpf.csproj -c Release -o "$Dist\samples\wpf"
if ($LASTEXITCODE -ne 0) { throw "WPF sample build failed." }
Pop-Location

Write-Host "==> Running Optional Serverless tests..."
Push-Location (Join-Path $Root "sdk\serverless")
node --test test\*.test.mjs
if ($LASTEXITCODE -ne 0) { throw "Serverless tests failed." }
Pop-Location

Copy-Item "$Root\config\donation.config.template.json" "$Dist\config\"
Copy-Item "$Root\LICENSE" "$Dist\"
Copy-Item "$Root\THIRD_PARTY_NOTICES.md" "$Dist\"

Write-Host "==> Release artifacts staged cleanly in $Dist"
