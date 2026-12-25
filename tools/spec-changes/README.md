# Changes to scenarios that are already filed

One patch for one task. The task applies its own patch with `git apply tools/spec-changes/DL-64.patch`,
changes the code to agree, and keeps the number of scenarios of every finished task. The reasons are
in `docs/DIFFERENCES.md`, section 4. A task changes `spec/` in no other way.
