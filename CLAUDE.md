# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. Its rules apply to every task and override convenience.

Short form: implement from `spec/` only; never look for or read the source of another date library;
zone data only from IANA; words only from CLDR, other independent public sources and the scenarios;
do not change `spec/`; do not publish; keep `tools/gate.sh` green.
