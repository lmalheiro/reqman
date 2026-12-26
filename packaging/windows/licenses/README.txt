What this installation of reqman holds
==============================================================================

reqman itself is reqman-desktop.exe, reqman.exe and reqman-editor.exe, under the
Apache License 2.0. This directory has:

  reqman.txt         the licence of reqman
  libraries.txt      the libraries that are compiled into those three programs,
                     and into the page that they show, with their licences
  rust-library.html  the same for the standard library of Rust
  poppler.txt        the licences of Poppler and of the libraries that it loads
  graphviz.txt       the licences of Graphviz and of the libraries that it loads

The source code of reqman is at https://github.com/lmalheiro/reqman

The other directories hold the programs of others that reqman starts. They are
as their projects built them. reqman holds no code of theirs, and each is under
a licence of its own:

==============================================================================
Part:    Git for Windows 2.56.1, without what only a person would use (MinGit)
Files:   git
Licence: GPL-2.0-only
Texts:   git\LICENSE.txt, git\ucrt64\share\licenses, git\usr\share\licenses
From:    https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/MinGit-2.56.1.2-64-bit.zip
Source:  https://github.com/git-for-windows/git/archive/refs/tags/v2.56.1.windows.2.tar.gz

It comes with programs and libraries of MSYS2, many under the GPL or the LGPL,
version 3 or later: git\etc\package-versions.txt lists them. Their source code is
at https://repo.msys2.org/msys/sources/ and
https://repo.msys2.org/mingw/sources/, and what Git for Windows builds itself is
at https://github.com/git-for-windows

==============================================================================
Part:    Poppler 26.09.0, its program pdftocairo
Files:   poppler
Licence: GPL-2.0-only OR GPL-3.0-only
Texts:   licenses\poppler.txt
From:    https://github.com/oschwartz10612/poppler-windows/releases/download/v26.09.0-0/Release-26.09.0-0.zip
Source:  https://poppler.freedesktop.org/poppler-26.09.0.tar.xz

==============================================================================
Part:    Graphviz 16.1.3, its program dot
Files:   graphviz
Licence: EPL-2.0
Texts:   licenses\graphviz.txt
From:    https://gitlab.com/api/v4/projects/4207231/packages/generic/graphviz-releases/16.1.3/windows_10_cmake_Release_Graphviz-16.1.3-win64.zip
Source:  https://gitlab.com/graphviz/graphviz/-/tree/16.1.3

==============================================================================
Part:    Python 3.14.11
Files:   python
Licence: PSF-2.0
Texts:   python\LICENSE.txt, which has those of the libraries in it as well
From:    https://www.python.org/ftp/python/3.14.11/python-3.14.11-embed-amd64.zip
Source:  https://www.python.org/ftp/python/3.14.11/Python-3.14.11.tar.xz

==============================================================================
Part:    Jinja2 3.1.6
Files:   python\jinja2
Licence: BSD-3-Clause
Texts:   python\jinja2-3.1.6.dist-info\licenses
From:    https://files.pythonhosted.org/packages/62/a1/3d680cbfd5f4b8f15abc1d571870c5fc3e594bb582bc3b64ea099db13e56/jinja2-3.1.6-py3-none-any.whl
Source:  https://github.com/pallets/jinja/tree/3.1.6

==============================================================================
Part:    MarkupSafe 3.0.4
Files:   python\markupsafe
Licence: BSD-3-Clause
Texts:   python\markupsafe-3.0.4.dist-info\licenses
From:    https://files.pythonhosted.org/packages/80/f0/5792ff768a410f93ee3f84fc19345295ffc352d2c936b424cb37e514714c/markupsafe-3.0.4-cp314-cp314-win_amd64.whl
Source:  https://github.com/pallets/markupsafe/tree/3.0.4

==============================================================================
Part:    TeX Live 2026, the packages that LaTeX's drawings take
Files:   tex
Licence: free software, each package under a licence of its own
Texts:   tex\LICENSE.TL, tex\tlpkg\tlgs\COPYING
From:    https://mirror.ctan.org/systems/texlive/tlnet
Source:  https://mirror.ctan.org/systems/texlive/Source/

TeX Live's own installer put it there, without the documentation and the sources
of the packages. https://ctan.org/pkg/ has these, and tells the licence of each.
Among them are pdfTeX, under the GPL, Ghostscript, under the AGPL, and Perl; the
last two are for programs of TeX Live alone, and reqman starts neither. TeX Live
is a joint effort of the TeX user groups: https://tug.org/usergroups.html

==============================================================================

The page of each release of reqman has the source code of the Git and of the
Poppler that its installer carries: https://github.com/lmalheiro/reqman/releases

These programs hold work of two projects that ask to be named:

This software is based in part on the work of the Independent JPEG Group.
Portions of this software are copyright (C) 1996-2026 The FreeType Project
(www.freetype.org). All rights reserved.
