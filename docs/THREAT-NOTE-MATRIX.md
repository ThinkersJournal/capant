# Threat note: the matrix file

A matrix is a record of claims. CapAnt selects on it; it does not authenticate it. Whoever can edit the file, or the code that builds rows, can make a backend look capable.

## What is trusted

- **A `yes` row with a probe id.** The engine never runs or looks up the probe. A hand-written row with any probe name counts. `check` catches it only for providers the checking machine can probe.
- **Carried-over rows** (`inherited_from`). `generate` copies them from the committed file, so `check` cannot tell an edited one from a real one. They are listed in `Report::carried` and do not fail the check: review them.
- **A row with no `environment`** holds everywhere. Record `os`/`arch` when a result depends on them.
- **`Context`** (time, environment, tool versions) is what the caller says it is. A wrong clock changes what is stale.
- **Row text** (notes, reasons, probe ids) is printed by `explain`. Treat a matrix from elsewhere as untrusted text before showing it to a terminal or a model.

## What the engine holds to

No row, a `yes` without a probe, a stale row or a foreign environment is never `Yes`; a `No` beats a `Yes`; a malformed line refuses the whole file; there is no closest match. The crate does no I/O, has no `unsafe` code and no dependencies. It does not bound the size of what you give it: limit a file you did not write before parsing it.

## What to do

Review the matrix like code (protect the branch, require review). Run `check` in CI on every environment you claim. Use `max_age_secs` where a backend can change under you. Allow inherited rows only when you trust who committed them.

An `Evaluation` is a selection, not an access control: it does not stop code from opening a rejected backend.
