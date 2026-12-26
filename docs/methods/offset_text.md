
## OffsetParsed offset_text

Calculates: the offset in seconds as text `+HH:MM:SS`. Steps: calls `zone::period::offset_text` with the stored `offset`. No error.

## OffsetParsed formatted

Calculates: the display text of a parsed value. Steps: the civil fields as `YYYY-MM-DD HH:MM:SS` (zero-padded), a blank, the compact offset (`offset_compact`), a blank and the label. No error.

## parse_offset_datetime

Calculates: the civil fields, the UTC fields, the offset and the label of a date-time text with a zone part.
Steps: split at blanks (3 or 4 tokens); read the date and time of the first two tokens as fixed-width digits (year 1 to 9999, hour at most 23, the date must survive a round trip through epoch seconds); a third token that begins with `+` or `-` is a numeric offset (no seconds part; supported when some zone has used it, or when it is a multiple of 15 minutes within 14 hours); the instant is the wall time minus the offset; an optional fourth token (brackets removed) is an abbreviation that a zone must show at that instant with that offset and becomes the label; without it the label is the abbreviation of the preferred zone for that offset when it leads back to the same offset, else the numeric form. `Z` gives offset 0 and label `Z`. A zone name or an abbreviation is read through the zone names: a repeated local hour takes the later (standard) reading unless the abbreviation selects the other, and a skipped local time is rejected.
Errors: `ParseUnrecognized`, `ParseInvalidDate`, `ParseUnknownZone`, `ParseInvalidInZone`. The decisions are written in the module documentation; the scenarios are silent on them.
