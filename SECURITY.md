# Security Policy

## Supported versions

The latest version of `radixty` on crates.io receives security updates.

## Reporting a vulnerability

Do not open a public GitHub issue for a security problem.

Report it through GitHub private vulnerability reporting:

https://github.com/riya-amemiya/radixty/security/advisories/new

If that form is unavailable, email riya-amemiya+github@tokidux.com.

Include a description of the issue, steps to reproduce, affected versions, and
a proof of concept when you have one.

Please wait for a maintainer response before any public disclosure.

## What to report

Report defects in this crate, including panics, a decoder that accepts a text
which is not the encoding of the bytes it returns, and time or memory that
grows out of proportion on a crafted text, because other code compares tokens
and signatures in their encoded form.

The encoder and the decoders look letters up in tables, so their time can
depend on the bytes through the cache of the processor. The crate is not meant
for data whose timing an attacker can measure, and that dependence is not a
vulnerability.
