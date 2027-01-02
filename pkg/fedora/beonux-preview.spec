# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: GPL-3.0-or-later
# Cargo strips the programs, so there is nothing for a package of symbols.
%global debug_package %{nil}

Name:           beonux-preview
Version:        0.0.1
Release:        1%{?dist}
Summary:        Look at pictures and PDF files, read by a locked process
License:        GPL-3.0-or-later
URL:            https://github.com/beonux/beonux-preview
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}.tar.gz
Source1:        %{url}/releases/download/v%{version}/%{name}-%{version}-crates.tar.gz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.92
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  python3
BuildRequires:  pkgconfig(gtk4) >= 4.16
BuildRequires:  pkgconfig(poppler-glib)
BuildRequires:  libheif
Requires:       libheif

%description
Preview shows a picture or a PDF, and never changes it. A process of its own
reads the file, and gives up the files of the person, the network and other
programs before it reads the first byte.

%prep
%setup -q
# The crates come after the source, because both bring a .cargo/config.toml.
tar -C .. -xf %{SOURCE1}

%build
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make app PREFIX=%{_prefix}

%check
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
cargo test --frozen --workspace --exclude beonux-preview

%install
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make install PREFIX=%{_prefix} DESTDIR=%{buildroot}
# Most crates ask that their licence goes along with the program.
python3 -I scripts/crate_licences.py > %{buildroot}%{_datadir}/licenses/%{name}/crates.txt

%files
%license %{_datadir}/licenses/%{name}
%{_bindir}/beonux-preview
%{_prefix}/libexec/beonux-preview-reader
%{_datadir}/applications/org.beonux.Preview.desktop
%{_datadir}/bash-completion/completions/beonux-preview
%dir %{_docdir}/%{name}
%{_docdir}/%{name}/USER-MANUAL.md
%{_docdir}/%{name}/USER-MANUAL.fr.md
%{_datadir}/fish/vendor_completions.d/beonux-preview.fish
%{_mandir}/man1/beonux-preview.1*
%{_mandir}/fr/man1/beonux-preview.1*
%{_datadir}/zsh/site-functions/_beonux-preview

%changelog
* Thu Dec 31 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> - 0.0.1-1
- First package. It is not released yet.
