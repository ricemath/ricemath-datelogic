"""Write cobol/tests/t_invalid.cob and the function list of cobol/README.md.

Usage: gen_cobol.py [--check]
The input is the C header (capi/include/ricemath_datelogic.h). The binding has no date logic: a COBOL
program calls each C function directly with CALL "rm_datelogic_..." and needs no wrapper.
t_invalid.cob calls each function once with null pointers: the status must be RM-NULL-POINTER, the
detail must name an argument of the function, and the program must go on.
--check fails when a written file is not equal to the generated text.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_datelogic.h"
README = ROOT / "cobol" / "README.md"
INVALID = ROOT / "cobol" / "tests" / "t_invalid.cob"
START, END = "<!-- functions:start -->", "<!-- functions:end -->"
RSTART, REND = "<!-- reasons:start -->", "<!-- reasons:end -->"
ERRORS = ROOT / "src" / "error.rs"
ZERO = {"int64_t": "ZERO-64", "int32_t": "ZERO-32", "uint32_t": "ZERO-32", "size_t": "ZERO-SIZE", "double": "ZERO-DBL"}
KIND = {
    "int64_t": "BINARY-DOUBLE",
    "int32_t": "BINARY-LONG",
    "uint32_t": "BINARY-LONG",
    "size_t": "BINARY-C-LONG UNSIGNED",
    "double": "COMP-2",
}
GROUPS = {
    "rm_datelogic_detail": "RMDETAIL",
    "rm_datelogic_datetime": "RMDTIME",
    "rm_datelogic_difference": "RMDIFF",
}


def functions():
    """[(name, comment, [(c_type, name, is_pointer)])] in the order of the header."""
    out, comment = [], []
    for line in HEADER.read_text(encoding="utf-8").splitlines():
        m = re.match(r"^/\* (.*?) ?\*/$", line)
        if m:
            comment.append(m.group(1))
            continue
        m = re.match(r"^int32_t (rm_datelogic_\w+)\((.*)\);$", line)
        if m:
            params = []
            for p in (x.strip() for x in m.group(2).split(",")):
                p = p.replace("* *", "**")
                mm = re.match(r"^(?:const )?([\w]+) ?(\*{0,2})(\w+)$", p)
                assert mm, p
                params.append((mm.group(1), mm.group(3), bool(mm.group(2))))
            out.append((m.group(1), " ".join(comment), params))
        comment = []
    return out


def describe(params):
    """The text of the arguments, in order, each with its number from 0."""
    parts = []
    for i, (ctype, name, ptr) in enumerate(params):
        if ptr:
            how = "reference" if ctype in GROUPS or ctype in KIND or ctype == "uint8_t" else "handle"
            if ctype.startswith("rm_datelogic_") and ctype not in GROUPS:
                how = "handle"
        else:
            how = "value"
        parts.append(f"{i} `{name}` ({how} {ctype})")
    return ", ".join(parts)


def readme_list(funcs):
    lines = [START]
    for name, comment, params in funcs:
        lines.append(f"- `{name}`: {comment}")
        lines.append(f"  Arguments: {describe(params)}.")
    lines.append(END)
    return "\n".join(lines)


def reason_list():
    """The typed errors, numbered from 0 in the order of the enum of src/error.rs."""
    text = ERRORS.read_text(encoding="utf-8")
    head = text.split("pub enum Error {")[1].split("\n}\n")[0]
    variants = re.findall(r"^    ([A-Z]\w*),$", head, re.MULTILINE)
    arms = dict(re.findall(r"Error::(\w+) => \"([a-z/-]+)\"", text))
    return "\n".join([RSTART] + [f"- {i}: `{arms[v]}`" for i, v in enumerate(variants)] + [REND])


def invalid_program(funcs):
    out = [
        "      * Written by tools/gen_cobol.py: do not edit.",
        "      * Each C function is called once with null pointers and zeros.",
        "      * The status must be 1 (null pointer, then the argument is a",
        "      * number of an argument of the function) or 4 (typed error),",
        "      * and the kind must be the status.",
        "      * The program goes on after each call.",
        "       IDENTIFICATION DIVISION.",
        "       PROGRAM-ID. T-INVALID.",
        "       DATA DIVISION.",
        "       WORKING-STORAGE SECTION.",
        "       COPY rmstatus.",
        "       COPY rmdetail REPLACING ==:P:== BY ==DET==.",
        "       01  ZERO-64      BINARY-DOUBLE SIGNED VALUE 0.",
        "       01  ZERO-32      BINARY-LONG SIGNED VALUE 0.",
        "       01  ZERO-SIZE    BINARY-C-LONG UNSIGNED VALUE 0.",
        "       01  ZERO-DBL     COMP-2 VALUE 0.",
        "       01  NULL-PTR     USAGE POINTER VALUE NULL.",
        "       01  WS-STATUS    BINARY-LONG SIGNED VALUE 0.",
        "       01  WS-LIMIT     BINARY-LONG SIGNED VALUE 0.",
        "       01  WS-CALLS     PIC 9(4) VALUE 0.",
        "       01  WS-BAD       PIC 9(4) VALUE 0.",
        "       01  WS-NAME      PIC X(64).",
        "       PROCEDURE DIVISION.",
        "       MAIN-PARA.",
    ]
    for name, _comment, params in funcs:
        args = []
        for ctype, pname, ptr in params:
            if pname == "detail":
                args.append("BY REFERENCE DET")
            elif ptr:
                args.append("BY VALUE NULL-PTR")
            else:
                args.append(f"BY VALUE {ZERO[ctype]}")
        out.append(f"           MOVE -9 TO DET-ARG")
        out.append(f'           MOVE "{name}"')
        out.append("               TO WS-NAME")
        out.append(f"           MOVE {len(params)} TO WS-LIMIT")
        out.append("           CALL")
        out.append(f'               "{name}"')
        out.append("               USING")
        for a in args:
            out.append(f"               {a}")
        out.append("               RETURNING WS-STATUS")
        out.append("           PERFORM CHECK-ONE")
    out += [
        '           DISPLAY "invalid input: " WS-CALLS " functions, " WS-BAD',
        '               " wrong"',
        "           IF WS-BAD > 0",
        "               MOVE 1 TO RETURN-CODE",
        "           END-IF",
        "           STOP RUN.",
        "       CHECK-ONE.",
        "           ADD 1 TO WS-CALLS",
        "           IF WS-STATUS = RM-OK OR DET-KIND NOT = WS-STATUS",
        "              OR (WS-STATUS = RM-NULL-POINTER AND",
        "                  (DET-ARG < 0 OR DET-ARG >= WS-LIMIT))",
        "              OR (WS-STATUS NOT = RM-NULL-POINTER AND",
        "                  WS-STATUS NOT = RM-ERROR)",
        "               ADD 1 TO WS-BAD",
        '               DISPLAY "wrong: " WS-NAME " status " WS-STATUS',
        '                   " argument " DET-ARG',
        "           END-IF.",
    ]
    return "\n".join(out) + "\n"


def main():
    funcs = functions()
    check = "--check" in sys.argv
    text = README.read_text(encoding="utf-8")
    a, b = text.index(START), text.index(END) + len(END)
    new_readme = text[:a] + readme_list(funcs) + text[b:]
    a, b = new_readme.index(RSTART), new_readme.index(REND) + len(REND)
    new_readme = new_readme[:a] + reason_list() + new_readme[b:]
    todo = [(README, new_readme), (INVALID, invalid_program(funcs))]
    bad = False
    for path, content in todo:
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != content:
                print(f"gen_cobol: {path} differs from the generated text", file=sys.stderr)
                bad = True
        else:
            path.write_text(content, encoding="utf-8")
    sys.exit(1 if bad else 0)


main()
