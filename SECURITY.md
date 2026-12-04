# Security policy

## Supported versions

Only the latest release of Fileverge gets security fixes. Fixes ship as a new release; there is no
automatic update, so watch the repository's releases to hear about them.

## Reporting a vulnerability

Report it privately through GitHub: open the repository's **Security** tab and choose **Report a
vulnerability**. Please don't open a public issue for a security problem.

Include the Fileverge version, your operating system, what an attacker could do, and the steps to
reproduce it. You'll get a reply within seven days. When a fix is released, the advisory is
published with credit to you, unless you'd rather not be named.

## What counts

Fileverge promises to open compared files for reading only, to stay offline, and to keep the
interface away from the file system, clipboard and shell except through its own Rust commands.
Anything that breaks one of those promises is a vulnerability. Examples:

- Fileverge writing, moving or deleting anything in a compared location.
- A file's name or contents running script or reaching a Tauri command it shouldn't, in the app or
  in an exported HTML report.
- Fileverge making a network connection.
- The installers or release checksums not matching what the release workflow built.

The website at fileverge.pages.dev is in scope too.
