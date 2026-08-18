# roustabout

Rust network-analysis and anti-spam tool. Captures all server network
traffic — including SSH, VNC, and RDP client sessions and plain ICMP pings —
extracts per-flow packet metrics, and detects abusive/spam patterns (port
scans, brute-force logins, ping/connection floods). Metrics can be fed to
dashboards, alerting, or AI-based classifier bots.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the full design
(capture engine, protocol dissectors, flow tracking, detection rules, and
crate layout).

## Arch Linux and OniOS Packaging

The repository includes a PKGBUILD for Arch Linux and Arch-based systems such
as OniOS. It builds the `x86_64` release package, installs the command as
`/usr/bin/roustabout`, and installs the MIT license under
`/usr/share/licenses/roustabout/`.

On OniOS, build and install it from the repository with:

```bash
makepkg -si
```

For package review, run:

```bash
makepkg --printsrcinfo > .SRCINFO
namcap PKGBUILD
makepkg
namcap roustabout-*.pkg.tar.zst
```

The Rust workspace keeps `Cargo.lock` for reproducible local builds. The
PKGBUILD currently targets the published `v0.1.1` source archive, which was
released before that lockfile was added, so its build and test functions use
Cargo's normal dependency resolution. A future source release that includes
the lockfile should switch those commands to `--locked`.

Roustabout inspects live network traffic. Depending on the capture method and
OniOS security policy, running it may require root privileges or capabilities
such as `CAP_NET_RAW` and `CAP_NET_ADMIN`. The package does not grant those
permissions automatically.

## Publishing Releases

The release helper publishes the same release to GitHub and Codeberg, so you
can handle both forges in one shot instead of doing the same job twice:

```bash
./scripts/publish-release.sh --tag v0.1.2 --notes-file ChangeLog
```

The script can also take a positional tag, a release title, inline notes, or a
target branch or commit:

```bash
./scripts/publish-release.sh v0.1.2 \
	--name "Roustabout v0.1.2" \
	--notes-file ChangeLog \
	--target master
```

Tokens are read, in order, from command-line options, environment variables,
git configuration, or a hidden terminal prompt. Set `GITHUB_TOKEN`,
`CODEBERG_TOKEN`, and `GITLAB_TOKEN` for a clean non-interactive run. The
script discovers repository owners and names from the `github`, `codeberg`,
`gitlab`, and `onixos` remotes, with environment-variable overrides available
for all four destinations. Check `./scripts/publish-release.sh --help` for the
full list of options.

That is the setup: one command, both release pages, and no running around
between browser tabs.

## License

MIT License

Copyright (c) 2026 Mass Collaboration Labs

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

