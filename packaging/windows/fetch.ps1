# Lays out the programs that reqman's installer for Windows carries
# (ADR-ARCH.INSTALL-01): pdfTeX with the TeX Live packages that reqman.sty
# loads, Poppler's pdftocairo, Python with Jinja2, Graphviz and MinGit, in the
# directories where reqman looks for them (FDS-ARCH.PROGRAMS-01):
#
#     tex\bin\windows   poppler\bin   python   graphviz\bin   git\cmd
#
#     pwsh packaging/windows/fetch.ps1 -Out target\windows\stage
#
# Each download but TeX Live's is checked against the SHA-256 written here.
# TeX Live's installer checks each package that it fetches. The licences of
# the programs stay in their directories; Poppler and Git are under the GPL,
# so whoever hands the installer on also offers their sources.

# IMP-PACKAGE.WINFETCH-01: satisfy SDS-ARCH.PLATFORMS-04 partial: the programs that the installer for Windows carries; run by release.yml, and not yet on Windows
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
}
$TexLive = 'https://mirror.ctan.org/systems/texlive/tlnet'

New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$Work = Join-Path ([System.IO.Path]::GetTempPath()) ("reqman-fetch-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $Work | Out-Null

# A file, as its pin says it is.
function Get-Pinned([string]$Name) {
    $pin = $Pinned[$Name]
    $file = Join-Path $Work ($Name + '.zip')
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

    # TeX Live, portable: the collections that hold what reqman.sty and
    # reqman-uml.sty load, and Latin Modern, without documentation.
    $installer = Join-Path $Work 'install-tl.zip'
    Invoke-WebRequest -Uri "$TexLive/install-tl.zip" -OutFile $installer
    Expand-Into $installer (Join-Path $Work 'tl')
    $tl = (Get-ChildItem -Directory (Join-Path $Work 'tl') | Select-Object -First 1).FullName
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
    & "$tl\install-tl-windows.bat" -no-gui -profile $tlprofile -repository $TexLive
    if ($LASTEXITCODE -ne 0) { throw "TeX Live's installer ended with $LASTEXITCODE" }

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
