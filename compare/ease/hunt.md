# Task: find the fault

A user of this {language} package has written to us. `COMPLAINT.md` has all that we know: they aren't programmers and can't give a small example. There is one fault behind it. All tests in this folder pass.

`{source}` {summary}. The other packages in this folder are what they need. Comments that point to a `SPEC.md` mean a page that isn't here: go by the comments and the tests.

1. Find the cause, and correct it where it is. Break nothing else, and change no more than that takes.
2. Add a test to `{tests}` that fails with the fault and passes without it. It should use the public functions only.

- Run the toolchain only as `{command}`, from this folder: for example {examples}. It is the normal tool, with a log.
- {help}
- Work only from this folder and the toolchain's own documentation, and keep any scratch files in this folder too, outside `packages`. Don't look at other folders on this machine or at the web.

You are done when the cause is gone and your test is in place. Then stop. Other tests that you can't see decide the score.
