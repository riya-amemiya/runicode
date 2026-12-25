# Security Policy

## Supported versions

The latest version of `runicode` on crates.io receives security updates.

## Reporting a vulnerability

Do not open a public GitHub issue for a security problem.

Report it through GitHub private vulnerability reporting:

https://github.com/riya-amemiya/runicode/security/advisories/new

If that form is unavailable, email riya-amemiya+github@tokidux.com.

Include a description of the issue, steps to reproduce, affected versions, and
a proof of concept when you have one.

Please wait for a maintainer response before any public disclosure.

## What to report

Report defects in this crate, including panics, time or memory that grows out
of proportion on crafted text or ranges, a property, a case set, a
normalization, or an IDNA mapping that differs from the Unicode data, because
other code compares names and filters text with them, and a way to change the
tables through the download of the generator.
