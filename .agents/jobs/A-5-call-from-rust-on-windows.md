---
id: A-5
title: A Rust program on Windows calls Atrium's plane conversion
status: waiting
waits_on: A-2
agent:
---

# A-5: Call Atrium from Rust on Windows

This one needs Daniel's Windows PC.

## Why

Much GIS and BIM software runs on Windows, and a program in another language can only use Atrium there if this works. Kanizu, a Rust app, is one example. Blood calls its Windows support [experimental](https://github.com/anomalyco/blood/blob/v0.0.23/docs/windows-bootstrap.md) and says its C interface tests passed on an earlier compiler and haven't been run again since. This is a trial, and "it doesn't work yet" is a useful answer.

## Do

1. Reuse the small export package from A-3 if it's merged. Otherwise make one under `packages/graft` that exports forward and inverse over slices.
2. Build it on Windows with `blood build --emit cdylib --emit-header`. Blood can't make a static library for Windows.
3. Call it from a small Rust program in `examples/rust-host/`, with no dependencies. Check the reference values from A-2.
4. Try bad input, such as a null pointer and an invalid zone. The Rust program must get an error and keep running.
5. Write the steps, versions and result in the example's README.

## Leave alone

- Kanizu's repository.
- Built files. `.gitignore` keeps `.dll`, `.lib` and `.exe` out, and that stays.

## Done when

- The program prints matching values on Daniel's PC, or the README says exactly where it stops.

## Checks

Run on Windows 10 or 11 with the Visual Studio Build Tools and Clang 16 or newer. A cloud workspace on Linux can prepare the code but can't prove it.

## Ask Daniel first if

- Anything has to be installed on his PC.
