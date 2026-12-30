& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $repository = 'jaoangeloni/casyopea'
    $version = if ($env:CASYOPEA_VERSION) { $env:CASYOPEA_VERSION } else { 'latest' }
    $folder = if ($env:CASYOPEA_INSTALL_DIR) { $env:CASYOPEA_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\casyopea' }

    if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64' -and $env:PROCESSOR_ARCHITEW6432 -ne 'AMD64' -and $env:PROCESSOR_ARCHITECTURE -ne 'ARM64') {
        throw "casyopea: there is no download for $env:PROCESSOR_ARCHITECTURE yet."
    }
    $target = 'x86_64-pc-windows-msvc'
    $archive = "casyopea-$target.zip"
    $source = if ($env:CASYOPEA_DOWNLOAD_URL) {
        $env:CASYOPEA_DOWNLOAD_URL
    } elseif ($version -eq 'latest') {
        "https://github.com/$repository/releases/latest/download"
    } else {
        "https://github.com/$repository/releases/download/$version"
    }

    $work = Join-Path ([IO.Path]::GetTempPath()) ("casyopea-" + [Guid]::NewGuid())
    New-Item -ItemType Directory -Path $work | Out-Null
    try {
        Write-Host "Downloading $archive"
        foreach ($file in @($archive, "$archive.sha256")) {
            try {
                Invoke-WebRequest -UseBasicParsing -Uri "$source/$file" -OutFile (Join-Path $work $file)
            } catch {
                throw "casyopea: could not download $source/$file"
            }
        }

        $expected = ((Get-Content (Join-Path $work "$archive.sha256") -Raw).Trim() -split '\s+')[0]
        $bytes = [IO.File]::ReadAllBytes((Join-Path $work $archive))
        $found = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($bytes)) -replace '-'
        if (-not $expected -or $expected -ne $found) {
            throw 'casyopea: the checksum does not match, nothing was installed.'
        }

        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::ExtractToDirectory((Join-Path $work $archive), $work)
        New-Item -ItemType Directory -Path $folder -Force | Out-Null
        Copy-Item (Join-Path $work 'casyopea.exe') (Join-Path $folder 'casyopea.exe') -Force
    } finally {
        Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
    }

    $installed = & (Join-Path $folder 'casyopea.exe') --version
    Write-Host "Installed $installed in $folder"

    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    $folders = @($userPath -split ';' | Where-Object { $_ })
    if ($folders -contains $folder) {
        Write-Host 'Run: casyopea'
    } elseif ($env:CASYOPEA_NO_MODIFY_PATH) {
        Write-Host "Add $folder to your PATH, then run: casyopea"
    } else {
        [Environment]::SetEnvironmentVariable('Path', (($folders + $folder) -join ';'), 'User')
        Write-Host 'Added to your PATH. Open a new Windows Terminal and run: casyopea'
    }
}
