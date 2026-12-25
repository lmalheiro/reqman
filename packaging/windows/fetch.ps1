# Lays out the programs that reqman's installer for Windows carries
# (ADR-ARCH.INSTALL-01): pdfTeX with the TeX Live packages that reqman.sty
# loads, Poppler's pdftocairo, Python with Jinja2, Graphviz and MinGit, in the
# directories where reqman looks for them (FDS-ARCH.PROGRAMS-01):
#
#     tex\bin\windows   poppler\bin   python   graphviz\bin   git\cmd
#
#     pwsh packaging/windows/fetch.ps1 -Out target\windows\stage
#
# Nothing is laid out unchecked (SDS-ARCH.PLATFORMS-05). Each download but
# TeX Live's is checked against the SHA-256 written here. TeX Live changes from
# day to day, so its signature is checked instead: GnuPG's gpg for Windows,
# pinned here, checks install-tl.zip against TeX Live's key, whose fingerprint
# is written here; the installer, given that gpg, checks the database of the
# packages with the keys of that zip, and each package against its checksum in
# that database. It needs 7-Zip, to unpack GnuPG, which goes into no installer.
# The licences of the programs stay in their directories; Poppler and Git are
# under the GPL, so whoever hands the installer on also offers their sources.

# IMP-PACKAGE.WINFETCH-01: satisfy SDS-ARCH.PLATFORMS-05 partial: the programs that the installer for Windows carries, each checked before it is laid out; run by release.yml on Windows Server 2025
param([Parameter(Mandatory = $true)][string]$Out)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$Pinned = @{
    poppler  = @{
        Url    = 'https://github.com/oschwartz10612/poppler-windows/releases/download/v26.09.0-0/Release-26.09.0-0.zip'
        Sha256 = '7a6f256a0ddf7536182246a5733331bf4677cbcc34f4663774947ad34556c8d0'
    }
    python   = @{
        Url    = 'https://www.python.org/ftp/python/3.14.11/python-3.14.11-embed-amd64.zip'
        Sha256 = '52b9775fe08eb7344068fb2ea161482cd78fdccbbe921603271cd60aaaec5964'
    }
    jinja2   = @{
        Url    = 'https://files.pythonhosted.org/packages/62/a1/3d680cbfd5f4b8f15abc1d571870c5fc3e594bb582bc3b64ea099db13e56/jinja2-3.1.6-py3-none-any.whl'
        Sha256 = '85ece4451f492d0c13c5dd7c13a64681a86afae63a5f347908daf103ce6d2f67'
    }
    markupsafe = @{
        Url    = 'https://files.pythonhosted.org/packages/80/f0/5792ff768a410f93ee3f84fc19345295ffc352d2c936b424cb37e514714c/markupsafe-3.0.4-cp314-cp314-win_amd64.whl'
        Sha256 = 'c1bc67752d5f21013cfe430df4062441714eab79f65a6a05e01505957e9c35fe'
    }
    graphviz = @{
        Url    = 'https://gitlab.com/api/v4/projects/4207231/packages/generic/graphviz-releases/16.1.3/windows_10_cmake_Release_Graphviz-16.1.3-win64.zip'
        Sha256 = '8713d2d0f19294c163d56650b8bf53f41030fc4308ce2389efd075d818428573'
    }
    git      = @{
        Url    = 'https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/MinGit-2.56.1.2-64-bit.zip'
        Sha256 = 'e9a9cad9be796c049d2bf709aadb728d85615011675b8e0c67548bda66f30d28'
    }
    # GnuPG for Windows, which checks TeX Live's signatures. Its own signature
    # is by Werner Koch's key 6DAA6E64A76D2840571B4902528897B826403ADA, which
    # gnupg.org lists among GnuPG's release keys.
    gnupg    = @{
        Url    = 'https://gnupg.org/ftp/gcrypt/binary/gnupg-w32-2.5.25_20261209.exe'
        Sha256 = '2924fd01ae92803a8bea9a0ee5ea3b04b92bf099666e8f40de326515872cdc04'
    }
}
$TexLive = 'https://mirror.ctan.org/systems/texlive/tlnet'
# TeX Live Distribution <tex-live@tug.org>, as keys.openpgp.org also gives it
# for that address. TeX Live renews its signing subkey every year.
$TexLiveKey = 'C78B82D8C79512F79CC0D7C80D5E5D9106BAB6BC'

New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$Work = Join-Path ([System.IO.Path]::GetTempPath()) ("reqman-fetch-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $Work | Out-Null

# A file, as its pin says it is.
function Get-Pinned([string]$Name) {
    $pin = $Pinned[$Name]
    $file = Join-Path $Work ($Name + [System.IO.Path]::GetExtension(([uri]$pin.Url).AbsolutePath))
    Invoke-WebRequest -Uri $pin.Url -OutFile $file
    $hash = (Get-FileHash -Algorithm SHA256 $file).Hash.ToLowerInvariant()
    if ($hash -ne $pin.Sha256) {
        throw "$Name from $($pin.Url) is not the file pinned here: its SHA-256 is $hash"
    }
    $file
}

function Expand-Into([string]$File, [string]$Directory) {
    New-Item -ItemType Directory -Force -Path $Directory | Out-Null
    [System.IO.Compression.ZipFile]::ExtractToDirectory($File, $Directory, $true)
}
Add-Type -AssemblyName System.IO.Compression.FileSystem

# 7-Zip, which unpacks GnuPG's installer without running it.
function Find-SevenZip {
    $found = Get-Command 7z -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($found) { return $found.Source }
    if ($env:ProgramFiles -and (Test-Path (Join-Path $env:ProgramFiles '7-Zip\7z.exe'))) {
        return Join-Path $env:ProgramFiles '7-Zip\7z.exe'
    }
    throw 'fetch.ps1 needs 7-Zip, to unpack GnuPG: https://7-zip.org'
}

# Stops unless $Signature is a good signature of $Signed by TeX Live's key.
# $Keyring needs no trust: it may hold any key, but only a signature by the key
# whose fingerprint is written here passes.
function Assert-TexLive([string]$Gpg, [string]$Keyring, [string]$Signed, [string]$Signature) {
    $keys = Join-Path $Work 'texlive-keys'
    New-Item -ItemType Directory -Force -Path $keys | Out-Null
    Copy-Item -Force $Keyring (Join-Path $keys 'texlive.gpg')
    $status = @(& $Gpg --homedir $keys --batch --no-autostart --no-default-keyring --keyring texlive.gpg `
            --status-fd 1 --verify $Signature $Signed 2>$null)
    $verdict = $LASTEXITCODE
    $signers = @($status | Where-Object { $_ -match '^\[GNUPG:\] VALIDSIG ' } |
            ForEach-Object { ($_.Trim() -split ' ')[-1] })
    $doubts = @($status | Where-Object { $_ -match '^\[GNUPG:\] (BADSIG|ERRSIG|EXPSIG|EXPKEYSIG|REVKEYSIG|NO_PUBKEY) ' })
    if ($verdict -ne 0 -or $doubts.Count -gt 0 -or $signers -notcontains $TexLiveKey) {
        throw "$Signed does not carry TeX Live's signature: $($status -join ' | ')"
    }
}

# install-tl.zip, its checksum and the checksum's signature, the three from one
# mirror of TeX Live, into $Directory; gives back that mirror's address.
# $Repository is mirror.ctan.org's, which sends each request to a mirror of its
# choosing, and two mirrors may stand at different days. Where the mirror does
# not answer, answers with an error or stops halfway, it asks again, and
# mirror.ctan.org may choose another: four times at most. Some mirrors refuse a
# client that calls itself a browser, as PowerShell does unless told otherwise,
# so it names itself as $Agent.
function Get-TexLiveInstaller([string]$Repository, [string]$Directory, [string]$Agent) {
    for ($attempt = 1; ; $attempt++) {
        try {
            $answer = Invoke-WebRequest -Uri "$Repository/install-tl.zip" -PassThru -UserAgent $Agent `
                -OutFile (Join-Path $Directory 'install-tl.zip')
            $mirror = $answer.BaseResponse.RequestMessage.RequestUri.AbsoluteUri
            if ($mirror -notmatch '/install-tl\.zip$') { throw "install-tl.zip came from $mirror" }
            $mirror = $mirror -replace '/install-tl\.zip$', ''
            foreach ($name in 'install-tl.zip.sha512', 'install-tl.zip.sha512.asc') {
                Invoke-WebRequest -Uri "$mirror/$name" -OutFile (Join-Path $Directory $name) -UserAgent $Agent
            }
            return $mirror
        }
        catch {
            # A failure of the network or of the mirror, in whatever PowerShell
            # wraps it: a download cut short comes in an AggregateException.
            # Any other failure is no mirror's, and another would not help.
            $network = $false
            for ($e = $_.Exception; $e; $e = $e.InnerException) {
                $http = $e -is [System.Net.Http.HttpRequestException]
                $network = $network -or $http -or ($e.GetType().Namespace -in 'System.Net.Http', 'System.Net.Sockets')
            }
            if ($attempt -ge 4 -or -not $network) { throw }
            Write-Host "A mirror of TeX Live failed, at attempt $attempt of 4: $($_.Exception.Message)"
            Start-Sleep -Seconds 5
        }
    }
}

try {
    # Poppler: the directory that holds pdftocairo, with its libraries.
    $unpacked = Join-Path $Work 'poppler'
    Expand-Into (Get-Pinned 'poppler') $unpacked
    $bin = (Get-ChildItem -Recurse -Filter 'pdftocairo.exe' $unpacked | Select-Object -First 1).Directory
    New-Item -ItemType Directory -Force -Path "$Out\poppler\bin" | Out-Null
    Copy-Item -Recurse -Force "$($bin.FullName)\*" "$Out\poppler\bin"

    # Python, whose own directory is on its path already, with Jinja2.
    Expand-Into (Get-Pinned 'python') "$Out\python"
    Expand-Into (Get-Pinned 'jinja2') "$Out\python"
    Expand-Into (Get-Pinned 'markupsafe') "$Out\python"

    # Graphviz, with its plugins and their configuration in bin.
    $unpacked = Join-Path $Work 'graphviz'
    Expand-Into (Get-Pinned 'graphviz') $unpacked
    $top = Get-ChildItem -Directory $unpacked | Select-Object -First 1
    Copy-Item -Recurse -Force $top.FullName "$Out\graphviz"

    # MinGit: cmd\git.exe and what it needs.
    Expand-Into (Get-Pinned 'git') "$Out\git"

    # GnuPG, for the signatures of TeX Live: its gpg.exe with the libraries
    # beside it. It stays here.
    $gnupg = Join-Path $Work 'gnupg'
    & (Find-SevenZip) x -y "-o$gnupg" (Get-Pinned 'gnupg') | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "7-Zip could not unpack GnuPG: it ended with $LASTEXITCODE" }
    $gpg = Join-Path $gnupg 'bin\gpg.exe'
    if (-not (Test-Path $gpg)) { throw "GnuPG's installer holds no bin\gpg.exe" }

    # TeX Live, all of it from one mirror, to which the script names itself
    # as PowerShell alone.
    $installer = Join-Path $Work 'install-tl.zip'
    $mirror = Get-TexLiveInstaller $TexLive $Work "PowerShell/$($PSVersionTable.PSVersion)"

    # The installer, as TeX Live signed it. Nothing of it runs before.
    Expand-Into $installer (Join-Path $Work 'tl')
    $tl = (Get-ChildItem -Directory (Join-Path $Work 'tl') | Select-Object -First 1).FullName
    Assert-TexLive $gpg "$tl\tlpkg\gpg\pubring.gpg" (Join-Path $Work 'install-tl.zip.sha512') `
        (Join-Path $Work 'install-tl.zip.sha512.asc')
    $listed = (Get-Content -Raw (Join-Path $Work 'install-tl.zip.sha512')).Trim() -split '\s+'
    $hash = (Get-FileHash -Algorithm SHA512 $installer).Hash.ToLowerInvariant()
    if ($listed.Count -ne 2 -or $listed[1] -ne 'install-tl.zip' -or $listed[0].ToLowerInvariant() -ne $hash) {
        throw "install-tl.zip from $mirror is not the one that TeX Live signed"
    }

    # TeX Live, portable: the collections that hold what reqman.sty and
    # reqman-uml.sty load, and Latin Modern, without documentation.
    $tex = ($Out + '\tex').Replace('\', '/')
    $tlprofile = Join-Path $Work 'reqman.profile'
    @"
selected_scheme scheme-custom
TEXDIR $tex
TEXMFLOCAL $tex/texmf-local
TEXMFSYSVAR $tex/texmf-var
TEXMFSYSCONFIG $tex/texmf-config
TEXMFVAR $tex/texmf-var
TEXMFCONFIG $tex/texmf-config
TEXMFHOME $tex/texmf-local
binary_windows 1
collection-basic 1
collection-latex 1
collection-latexrecommended 1
collection-latexextra 1
collection-pictures 1
collection-fontsrecommended 1
instopt_adjustpath 0
instopt_adjustrepo 0
instopt_letter 0
instopt_portable 1
instopt_write18_restricted 1
tlpdbopt_autobackup 0
tlpdbopt_desktop_integration 0
tlpdbopt_file_assocs 0
tlpdbopt_install_docfiles 0
tlpdbopt_install_srcfiles 0
tlpdbopt_w32_multi_user 0
"@ | Set-Content -Encoding ascii $tlprofile

    # The installer checks the database of the packages with the first gpg on
    # its PATH, which is GnuPG's here: it hands gpg paths with drive letters,
    # which a gpg of MSYS2, such as Git for Windows's, takes for relative ones.
    # With -verify-downloads it stops if it finds no gpg; it goes on, though,
    # with a key missing or expired, so its report must say "(verified)".
    $saved = @{}
    foreach ($name in 'PATH', 'TL_GNUPG', 'TL_GNUPGHOME', 'TL_GNUPGARGS') {
        $saved[$name] = [Environment]::GetEnvironmentVariable($name)
    }
    try {
        $env:PATH = (Split-Path $gpg) + [System.IO.Path]::PathSeparator + $env:PATH
        foreach ($name in 'TL_GNUPG', 'TL_GNUPGHOME', 'TL_GNUPGARGS') {
            [Environment]::SetEnvironmentVariable($name, $null)
        }
        & "$tl\install-tl-windows.bat" -no-gui -verify-downloads -profile $tlprofile -repository $mirror |
            Tee-Object -Variable report
        if ($LASTEXITCODE -ne 0) { throw "TeX Live's installer ended with $LASTEXITCODE" }
    }
    finally {
        foreach ($name in $saved.Keys) { [Environment]::SetEnvironmentVariable($name, $saved[$name]) }
    }
    if (-not ($report -match '^Installing TeX Live .* \(verified\)\s*$')) {
        throw "TeX Live's installer did not check the signature of the packages that it installed"
    }

    foreach ($program in 'tex\bin\windows\pdflatex.exe', 'tex\bin\windows\kpsewhich.exe', 'poppler\bin\pdftocairo.exe',
        'python\python.exe', 'graphviz\bin\dot.exe', 'git\cmd\git.exe') {
        if (-not (Test-Path (Join-Path $Out $program))) { throw "the layout lacks $program" }
    }
    & "$Out\python\python.exe" -c 'import jinja2, markupsafe'
    if ($LASTEXITCODE -ne 0) { throw 'Python does not find Jinja2' }
}
finally {
    Remove-Item -Recurse -Force $Work -ErrorAction SilentlyContinue
}
