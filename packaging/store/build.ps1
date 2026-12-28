$ErrorActionPreference = 'Stop'
if ($env:STORE_IDENTITY -notmatch '^[A-Za-z0-9.-]{3,50}$' -or
    $env:STORE_VERSION -notmatch '^\d+\.\d+\.\d+\.\d+$' -or
    [string]::IsNullOrWhiteSpace($env:STORE_PUBLISHER)) { throw 'Invalid Store identity' }
if (!(Test-Path 'store-payload/rustdesk.exe')) { throw 'Missing application' }
New-Item -ItemType Directory -Force 'store-payload/Assets' | Out-Null
Add-Type -AssemblyName System.Drawing
$icon = [System.Drawing.Icon]::ExtractAssociatedIcon((Resolve-Path 'store-payload/rustdesk.exe').Path)
$bitmap = $icon.ToBitmap()
foreach ($size in @(50, 150, 44)) {
    $image = [System.Drawing.Bitmap]::new($size, $size)
    $graphics = [System.Drawing.Graphics]::FromImage($image)
    $graphics.Clear([System.Drawing.Color]::FromArgb(57,117,0))
    $graphics.DrawImage($bitmap, 0, 0, $size, $size)
    $image.Save((Join-Path (Resolve-Path 'store-payload/Assets') "Logo$size.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose()
    $image.Dispose()
}
$bitmap.Dispose()
$icon.Dispose()
$publisher = [System.Security.SecurityElement]::Escape($env:STORE_PUBLISHER)
$manifest = @"
<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap rescap">
 <Identity Name="$env:STORE_IDENTITY" Publisher="$publisher" Version="$env:STORE_VERSION" ProcessorArchitecture="x64"/>
 <Properties><DisplayName>Suporte 360BH</DisplayName><PublisherDisplayName>360BH</PublisherDisplayName><Logo>Assets\Logo50.png</Logo></Properties>
 <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0"/></Dependencies>
 <Resources><Resource Language="pt-BR"/></Resources>
 <Applications><Application Id="Support" Executable="rustdesk.exe" EntryPoint="Windows.FullTrustApplication">
 <uap:VisualElements DisplayName="Suporte 360BH" Description="Suporte remoto autorizado 360BH" BackgroundColor="#397500" Square150x150Logo="Assets\Logo150.png" Square44x44Logo="Assets\Logo44.png"/>
 </Application></Applications>
 <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
"@
[IO.File]::WriteAllText((Join-Path (Resolve-Path 'store-payload') 'AppxManifest.xml'), $manifest, [Text.UTF8Encoding]::new($false))
$make = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin" -Recurse -Filter makeappx.exe |
    Where-Object { $_.FullName -match '\\x64\\' } | Sort-Object FullName -Descending | Select-Object -First 1
if (!$make) { throw 'Windows SDK MakeAppx not found' }
& $make.FullName pack /d store-payload /p 360BH-Store.msix /o
if ($LASTEXITCODE -ne 0) { throw 'MakeAppx failed' }
