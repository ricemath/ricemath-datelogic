# Methods: error

Source: `src/error.rs`. Each section tells what the function calculates and the real steps of the code. A section of a function in `../missing-citations.txt` is not complete: no published source is recorded.

## Error code

Calculates: the code text `STAGE/REASON` of an error. Steps: one `match` over all variants, one fixed text for each. No error; `const`.

## Error from_code

Calculates: the error of a code text. Steps: search `Error::ALL` for the variant whose `code()` equals the text; `None` when there is none.
