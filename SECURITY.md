# Security

deadloader downloads and unpacks files from the internet and changes files of a game, so security reports are welcome
and taken seriously.

## Supported versions
Only the latest release gets fixes. deadloader is in early development (0.x).

## Reporting a problem
Please report it privately, not in a public issue:
[Report a vulnerability](https://github.com/horexdev/deadloader/security/advisories/new) (GitHub's private reporting).

Useful in a report:
- the deadloader version (Settings → About) and your Windows version;
- what an attacker needs (a crafted archive, a mod page, a file in a folder, a network position) and what they gain;
- steps or a file that shows it. Do not send files that harm a PC without saying so.

This is a one-person project, so an answer can take a few days. A fix is released first; the report is published
with it, with credit if you want it.

## What counts
- Code execution, writing or deleting files outside the game's mod folder, `gameinfo.gi` and `deadloader-data`.
- A connection to a host that is not on the list in the README's Network section and that you did not allow.
- A way around the archive limits, the HTML clean-up of mod descriptions, or the link dialog.
- Anything that sends data about you anywhere.

Not a security problem of deadloader: what a mod does inside the game, and GameBanana's own site.

## Checking a download
Each release lists the SHA-256 of the zip and of the exe and carries a build attestation:
```
gh attestation verify deadloader-<version>-windows-x64.zip --repo horexdev/deadloader
```
The exe is not code-signed.
