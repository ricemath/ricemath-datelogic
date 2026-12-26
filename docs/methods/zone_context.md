# Methods: zone_context

Source: `src/zone/context.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## ZoneContext new

Calculates: a service with the base instant 2040-02-28 10:20:30 UTC in zone `Etc/UTC`. Steps: `with_now` of those fields. No error.

## ZoneContext with_now

Calculates: a service with a given base instant. Steps: new `ZoneNames`; the configured zone of the names is the system zone and the clock zone; the instant is the base; no environment; discovery methods unset. No error.

## ZoneContext names

Calculates: the zone-name service. Steps: a shared reference. No error.

## ZoneContext names_mut

Calculates: the zone-name service to change. Steps: a mutable reference. No error.

## ZoneContext set_environment

Calculates: sets a variable that discovery reads. Steps: inserts into the map `env`. No error.

## ZoneContext set_date_setting

Calculates: applies `TZ`, `FixedClock` or `RunningClock` (letter case ignored). Steps: `TZ` checks the zone (`known_zone`), sets the configured zone and the clock zone; a clock setting goes to `set_clock`; any other name is an error. A setting that cannot be used changes nothing. Errors: `ParseUnknownZone`, `ParseInvalidDate` (also a time that the zone skips), `ParseUnrecognized`.

## ZoneContext read_current_instant

Calculates: the current instant written with a pattern. Steps: the period of the clock zone at the instant (`period_at_utc`); an empty text when none; the local fields are the instant plus the offset; `%Y %m %d %H %M %S` give padded numbers, `%Z` the abbreviation, `%z` the compact offset, `%%` a percent; another directive stays as it is. No error.

## ZoneContext set_discovery_methods

Calculates: the list of discovery methods. Steps: the words are read in order: `env zone NAME`, `env offset NAME`, `file PATH`, `command LINE`, `cmdfield LINE N`, `gmtoff`, `tzdata PATH FOLDER`; an incomplete group, an unknown word or a bad number refuses the whole list (later discovery has no result). Error: `ParseUnrecognized`.

## ZoneContext current_zone

Calculates: the current zone. Steps: without `rediscover` the configured zone; with it the methods run in order: a method may skip, select a zone, select the universal zone and stop, or abort (no zone); the default is the universal zone; a chosen zone that the names accept becomes the configured zone and the system zone. `None` when the list was refused. No error.
