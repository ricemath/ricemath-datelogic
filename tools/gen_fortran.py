"""Write fortran/src/ricemath_datelogic.f90, fortran/test/test_errors.f90 and the function list of fortran/README.md.

Usage: gen_fortran.py [--check]
The input is the C header (capi/include/ricemath_datelogic.h) and the error list (src/error.rs).
The binding has no date logic: each Fortran subroutine only converts its arguments, calls the C
function of the same name and converts the result. --check fails when a file is not current.
"""

import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import gen_python as gp  # noqa: E402

ROOT = gp.ROOT
OUT = ROOT / "fortran" / "src" / "ricemath_datelogic.f90"
TEST = ROOT / "fortran" / "test" / "test_errors.f90"
README = ROOT / "fortran" / "README.md"
FLAGS = {
    "subtract", "backward", "later", "with_clock", "check_time", "has_flag", "no_normalize",
    "normalize", "us_order", "prefer_dst", "names",
}  # fmt: skip
RENAME = {"function": "function_name", "kind": "kind_code", "from": "from_value", "end": "end_seconds",
          "start": "start_seconds", "to": "to_value"}  # fmt: skip
HANDLE_TYPE = {"settings": "rm_settings", "recurrence": "rm_recurrence", "datevalue": "rm_datevalue",
               "business_calendar": "rm_business_calendar"}  # fmt: skip
CLOCK = ("now", "today")
# Functions that give a value for each input (false, not found or a name) and never reject one. The
# generated test checks that they do not reject a bad value and do not stop.
TOTAL = {
    "calendar_is_leap_year", "calendar_days_in_year", "calendar_date_of_day_number", "calendar_days_in_all_months",
    "calendar_civil_from_epoch", "calendar_is_valid_date_time", "calendar_is_valid_clock", "edge_calendar_shown",
    "edge_calendar_ordinal_date", "edge_calendar_numbered_day", "arithmetic_calcmode_from_name",
    "interval_calc_from_name", "interval_kind_from_name", "encoding_is_known", "encoding_auto_candidates",
    "language_wordtable_month_of", "language_wordtable_weekday_of", "language_wordtable_ordinal",
    "language_wordtable_to_english", "navigation_weekday_from_text", "supplied_date_text_flags",
    "supplied_time_text_flags", "zone_events_fields_from",
}  # fmt: skip


def wrap(head, items, tail="", indent="    "):
    """Lines of `head item, item tail` with continuation marks, none longer than 100 characters."""
    lines, cur = [], head
    for i, item in enumerate(items):
        piece = item + (", " if i < len(items) - 1 else tail)
        if len(cur) + len(piece.rstrip()) > 96 and cur.strip():
            lines.append(cur.rstrip() + " &")
            cur = indent + "  " + piece
        else:
            cur += piece
    lines.append(cur)
    return lines


def dummy_name(kind, name):
    if kind in ("text_out", "handle_out") or (kind.endswith("_out") and name == "out") or kind.startswith("num_out") and name == "out":
        return "result"
    return RENAME.get(name, name)


class Fn:
    """One C function, with the Fortran view of each argument."""

    def __init__(self, name, raw, spec, params):
        self.name, self.raw, self.spec, self.params = name, raw, spec, params
        self.free = name.endswith("_free")
        self.args = []  # (kind, dname, cname, ctype_or_handle)
        for kind, cname, _ in spec:
            ctype = kind.split(":")[1] if ":" in kind else None
            base = kind.split(":")[0]
            self.args.append((base, dummy_name(kind, cname), cname, ctype if ctype else cname))
        self.has_clock = any(k == "dt_in" and c in CLOCK for k, _, c, _ in self.args)

    def arg_names(self):
        """The dummy name of each C argument (the detail is not in the list)."""
        names = []
        for (kind, d, _c, _t), (_k, _n, count) in zip(self.args, self.spec):
            names += [d] * count
        return names

    def ordered(self):
        ins = [a for a in self.args if a[0].endswith("_in") and not (a[0] == "dt_in" and a[2] in CLOCK)]
        outs = [a for a in self.args if not a[0].endswith("_in")]
        clocks = [a for a in self.args if a[0] == "dt_in" and a[2] in CLOCK]
        return ins, outs, clocks


def fortran_type(a):
    kind, _d, cname, ctype = a
    if kind == "num_in":
        if cname in FLAGS:
            return "logical"
        return {"int32_t": "integer(c_int32_t)", "double": "real(c_double)"}.get(ctype, "integer(c_int64_t)")
    return {
        "text_in": "character(len=*)", "ints_in": "integer(c_int64_t)", "dt_in": "type(rm_datetime)",
        "diff_in": "type(rm_difference)", "dt_out": "type(rm_datetime)", "diff_out": "type(rm_difference)",
        "text_out": "character(len=:), allocatable", "bool_out": "logical",
        "dt_list_out": "type(rm_datetime), allocatable",
        "handle_in": "type(rm_" + "X)",
    }.get(kind, "integer(c_int64_t)")


def handle_of(fn, cname):
    for p in fn.params:
        m = re.match(r"(?:const )?rm_datelogic_(\w+) \*" + cname + "$", p)
        if m:
            return HANDLE_TYPE[m.group(1)]
    raise SystemExit(f"no handle type for {fn.name} {cname}")


def num_out_type(ctype):
    return {"int32_t": "integer(c_int32_t)", "uint32_t": "integer(c_int32_t)", "size_t": "integer(c_size_t)"}.get(
        ctype, "integer(c_int64_t)"
    )


def declaration(fn, a):
    """(declaration text, intent) of one dummy argument."""
    kind, d, cname, ctype = a
    if kind == "handle_in":
        t, intent = f"type({handle_of(fn, cname)})", "inout" if fn.free else "in"
    elif kind == "handle_out":
        t, intent = f"type({HANDLE_TYPE[ctype]})", "out"
    elif kind == "num_out":
        t, intent = num_out_type(ctype), "out"
    else:
        t = fortran_type(a)
        intent = "out" if kind.endswith("_out") else "in"
    dim = ""
    if kind == "ints_in":
        dim = "(:)"
    elif kind == "dt_list_out":
        dim = "(:)"
    elif kind == "num_out" and ctype == "uint32_t":
        dim = "(12)"
    opt = ", optional" if kind == "dt_in" and cname in CLOCK else ""
    return f"{t}, intent({intent}){opt} :: {d}{dim}"


def c_interface(fn):
    """The lines of the bind(C) interface of one C function."""
    names = [r.replace("*", "") for r in fn.raw]
    cn = [("c_" + n if n in ("detail",) else n) for n in names]  # noqa: F841
    decls, argnames = [], []
    for i, p in enumerate(fn.params):
        n = fn.raw[i]
        argnames.append(n)
        nxt = fn.params[i + 1] if i + 1 < len(fn.params) else ""
        if p.startswith(("const uint8_t *", "uint8_t *")):
            io = "in" if p.startswith("const") else "out"
            decls.append(f"character(kind=c_char), intent({io}) :: {n}(*)")
        elif p.startswith("const int64_t *"):
            decls.append(f"integer(c_int64_t), intent(in) :: {n}(*)")
        elif "* *" in p:
            decls.append(f"type(c_ptr), intent(out) :: {n}")
        elif re.match(r"(?:const )?rm_datelogic_(settings|recurrence|datevalue|business_calendar) \*", p):
            decls.append(f"type(c_ptr), value :: {n}")
        elif p.startswith("rm_datelogic_detail"):
            decls.append(f"type(rm_detail), intent(out) :: {n}")
        elif re.match(r"(const )?rm_datelogic_(datetime|difference) \*", p):
            m = re.match(r"(const )?rm_datelogic_(\w+) \*", p)
            dim = "(*)" if n == "out" and nxt.startswith("size_t capacity") else ""
            io = "in" if m.group(1) else ("inout" if dim else "out")
            decls.append(f"type(rm_{m.group(2)}), intent({io}) :: {n}{dim}")
        elif p.startswith("uint32_t *"):
            decls.append(f"integer(c_int32_t), intent(out) :: {n}(*)")
        elif p.startswith("size_t *"):
            decls.append(f"integer(c_size_t), intent(out) :: {n}")
        elif re.match(r"(int64_t|int32_t) \*", p):
            decls.append(f"integer(c_{p.split(' ')[0]}), intent(out) :: {n}")
        elif p.startswith("size_t "):
            decls.append(f"integer(c_size_t), value :: {n}")
        elif p.startswith("double "):
            decls.append(f"real(c_double), value :: {n}")
        elif p.startswith("uint32_t "):
            decls.append(f"integer(c_int32_t), value :: {n}")
        else:
            decls.append(f"integer(c_{p.split(' ')[0]}), value :: {n}")
    lines = wrap(f"    function c_{fn.name}(", argnames, f") bind(C, name='rm_datelogic_{fn.name}') result(w_rc)", "    ")
    lines.append("      import")
    lines += [f"      {d}" for d in decls]
    lines += ["      integer(c_int32_t) :: w_rc", f"    end function c_{fn.name}"]
    return lines


def call_args(fn):
    """The C call arguments, and the lines to run before and after the call."""
    pre, post, call = [], [], []
    for kind, d, cname, ctype in fn.args:
        if kind == "text_in":
            call += [f"{d} // c_null_char", f"int(len({d}), c_size_t)"]
        elif kind == "ints_in":
            call += [f"[{d}, 0_c_int64_t]", f"int(size({d}), c_size_t)"]
        elif kind in ("dt_in", "diff_in"):
            if cname in CLOCK:
                pre += [f"if (present({d})) then", f"  w_{d} = {d}", "else", f"  call w_clock(w_{d})", "end if"]
                call.append(f"w_{d}")
            else:
                call.append(d)
        elif kind == "handle_in":
            call.append(f"{d}%ptr")
        elif kind == "num_in":
            if cname in FLAGS:
                call.append(f"merge(1_c_int32_t, 0_c_int32_t, {d})")
            elif ctype == "int32_t":
                call.append(d)
            elif ctype == "double":
                call.append(d)
            elif ctype in ("uint32_t", "size_t"):
                call.append(f"int({d}, {'c_size_t' if ctype == 'size_t' else 'c_int32_t'})")
            else:
                call.append(d)
        elif kind == "bool_out":
            call.append(f"w_{d}")
            post.append(f"{d} = w_{d} /= 0")
        elif kind == "handle_out":
            call.append("w_ptr")
            post.append(f"{d}%ptr = w_ptr")
        elif kind == "text_out":
            call += ["w_buf", "int(size(w_buf), c_size_t)", "w_needed"]
        elif kind == "dt_list_out":
            call += ["w_dates", "int(size(w_dates), c_size_t)", "w_needed"]
        else:
            call.append(d)
    return pre, post, call


def wrapper(fn):
    ins, outs, clocks = fn.ordered()
    ordered = ins + outs + clocks
    dnames = [a[1] for a in ordered]
    L = wrap(f"  subroutine {fn.name}(", dnames + ["stat", "errmsg"], ")", "  ")
    for a in ordered:
        L.append("    " + declaration(fn, a))
    L += ["    integer, intent(out), optional :: stat", "    character(len=*), intent(inout), optional :: errmsg"]
    L.append("    integer(c_int32_t) :: w_code")
    L.append("    type(rm_detail) :: w_detail")
    names = fn.arg_names()
    L += wrap("    character(len=24), parameter :: w_names(*) = [character(len=24) :: ", [repr(n).replace('"', "'") for n in names], "]", "    ")
    if fn.free:
        h = fn.args[0][1]
        L += [f"    w_code = c_{fn.name}({h}%ptr, w_detail)", f"    call w_report(w_code, w_detail, w_names, stat, errmsg)", f"    if (w_code == 0_c_int32_t) {h}%ptr = c_null_ptr", f"  end subroutine {fn.name}"]
        return L
    kinds = {a[0] for a in fn.args}
    for a in fn.args:
        if a[0] == "bool_out":
            L.append(f"    integer(c_int32_t) :: w_{a[1]}")
        if a[0] == "dt_in" and a[2] in CLOCK:
            L.append(f"    type(rm_datetime) :: w_{a[1]}")
    if "handle_out" in kinds:
        L.append("    type(c_ptr) :: w_ptr")
    if "text_out" in kinds:
        L += ["    character(kind=c_char), allocatable :: w_buf(:)", "    integer(c_size_t) :: w_needed", "    integer(c_size_t) :: w_cap"]
    if "dt_list_out" in kinds:
        L += ["    type(rm_datetime), allocatable :: w_dates(:)", "    integer(c_size_t) :: w_needed", "    integer(c_size_t) :: w_cap"]
    pre, post, call = call_args(fn)
    call.append("w_detail")
    L += ["    " + x for x in pre]
    callline = wrap(f"      w_code = c_{fn.name}(", call, ")", "      ")
    if "text_out" in kinds or "dt_list_out" in kinds:
        buf = "w_buf" if "text_out" in kinds else "w_dates"
        init = "allocate(character(kind=c_char) :: w_buf(256))" if "text_out" in kinds else "allocate(w_dates(64))"
        L += ["    w_cap = 256_c_size_t", "    do"]
        L.append("      " + ("allocate(w_buf(w_cap))" if "text_out" in kinds else "allocate(w_dates(w_cap))"))
        L += callline
        L += ["      if (w_code /= 3_c_int32_t) exit", f"      deallocate({buf})", "      w_cap = max(w_needed, w_cap + 1_c_size_t)", "    end do"]
        del init
    else:
        L += ["    " + x[2:] if x.startswith("  ") else x for x in callline]
    L += ["    call w_report(w_code, w_detail, w_names, stat, errmsg)", "    if (w_code /= 0_c_int32_t) return"]
    for a in fn.args:
        if a[0] == "text_out":
            L += ["    call w_text(w_buf, w_needed, result)"]
        if a[0] == "dt_list_out":
            L += ["    allocate(dates(w_needed))", "    dates = w_dates(1:w_needed)"]
    L += ["    " + x for x in post]
    L.append(f"  end subroutine {fn.name}")
    return L


HEAD = '''! ricemath_datelogic.f90: Fortran binding of ricemath-datelogic. Written by tools/gen_fortran.py; do not edit.
! The module has no date logic. Each subroutine converts its arguments, calls the C function of the
! same name (prefix rm_datelogic_) and converts the result.
module ricemath_datelogic
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: rm_ok = 0
  integer, parameter, public :: rm_null_pointer = 1
  integer, parameter, public :: rm_invalid_utf8 = 2
  integer, parameter, public :: rm_buffer_too_small = 3
  integer, parameter, public :: rm_error = 4
  integer, parameter, public :: rm_panic = 5
  integer, parameter, public :: rm_int64 = c_int64_t
  integer, parameter, public :: rm_int32 = c_int32_t

  type, bind(C), public :: rm_datetime
    integer(c_int64_t) :: year = 1
    integer(c_int32_t) :: month = 1
    integer(c_int32_t) :: day = 1
    integer(c_int32_t) :: hour = 0
    integer(c_int32_t) :: minute = 0
    integer(c_int32_t) :: second = 0
    integer(c_int32_t) :: offset_seconds = 0
    integer(c_int32_t) :: zone_index = 0
  end type rm_datetime

  type, bind(C), public :: rm_difference
    integer(c_int64_t) :: years = 0
    integer(c_int64_t) :: months = 0
    integer(c_int64_t) :: weeks = 0
    integer(c_int64_t) :: days = 0
    integer(c_int64_t) :: hours = 0
    integer(c_int64_t) :: minutes = 0
    integer(c_int64_t) :: seconds = 0
  end type rm_difference

  type, bind(C) :: rm_detail
    integer(c_int32_t) :: kind = 0
    integer(c_int32_t) :: argument = -1
    integer(c_int32_t) :: reason = 0
  end type rm_detail

  type, public :: rm_settings
    type(c_ptr) :: ptr = c_null_ptr
  end type rm_settings
  type, public :: rm_recurrence
    type(c_ptr) :: ptr = c_null_ptr
  end type rm_recurrence
  type, public :: rm_datevalue
    type(c_ptr) :: ptr = c_null_ptr
  end type rm_datevalue
  type, public :: rm_business_calendar
    type(c_ptr) :: ptr = c_null_ptr
  end type rm_business_calendar

'''

HELPERS = '''
  ! The text of a failed call: status name, argument name and error code of the library.
  subroutine w_report(code, detail, names, stat, errmsg)
    integer(c_int32_t), intent(in) :: code
    type(rm_detail), intent(in) :: detail
    character(len=*), intent(in) :: names(:)
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    character(len=24) :: argument
    character(len=40) :: reason
    character(len=200) :: message
    if (code == 0_c_int32_t) then
      if (present(stat)) stat = 0
      return
    end if
    argument = 'none'
    if (detail%argument >= 0 .and. detail%argument < size(names)) argument = names(detail%argument + 1)
    reason = ''
    if (code == 4_c_int32_t) then
      if (detail%reason == -1_c_int32_t) then
        reason = 'pattern-invalid-regex'
      else if (detail%reason == -2_c_int32_t) then
        reason = 'pattern-no-match'
      else if (detail%reason >= 0 .and. detail%reason < size(reasons)) then
        reason = reasons(detail%reason + 1)
      end if
    end if
    write (message, '(a, ": argument ", a, ": ", a)') trim(status_name(code)), trim(argument), trim(reason)
    if (present(stat)) then
      stat = int(code)
      if (present(errmsg)) errmsg = message
    else
      error stop trim(message)
    end if
  end subroutine w_report

  function status_name(code) result(name)
    integer(c_int32_t), intent(in) :: code
    character(len=16) :: name
    select case (code)
    case (1_c_int32_t)
      name = 'null-pointer'
    case (2_c_int32_t)
      name = 'invalid-utf8'
    case (3_c_int32_t)
      name = 'buffer-too-small'
    case (4_c_int32_t)
      name = 'error'
    case default
      name = 'panic'
    end select
  end function status_name

  ! Text from a C buffer of a known length.
  subroutine w_text(buffer, needed, text)
    character(kind=c_char), intent(in) :: buffer(:)
    integer(c_size_t), intent(in) :: needed
    character(len=:), allocatable, intent(out) :: text
    integer :: i
    allocate (character(len=int(needed)) :: text)
    do i = 1, int(needed)
      text(i:i) = buffer(i)
    end do
  end subroutine w_text

  ! The clock of the system, as UTC fields. The library gives the arithmetic.
  subroutine w_clock(now)
    type(rm_datetime), intent(out) :: now
    integer :: v(8)
    integer(c_int64_t) :: seconds
    type(rm_datetime) :: local
    type(rm_detail) :: detail
    integer(c_int32_t) :: code
    call date_and_time(values=v)
    local = rm_datetime(int(v(1), c_int64_t), int(v(2), c_int32_t), int(v(3), c_int32_t), int(v(5), c_int32_t), &
                        int(v(6), c_int32_t), int(v(7), c_int32_t), 0_c_int32_t, 0_c_int32_t)
    code = c_calendar_epoch_seconds(local, seconds, detail)
    seconds = seconds - int(v(4), c_int64_t) * 60_c_int64_t
    code = c_calendar_civil_from_epoch(seconds, now, detail)
    if (code /= 0_c_int32_t) error stop 'ricemath_datelogic: the system clock is not usable'
  end subroutine w_clock
'''


def reasons_text():
    codes = gp.error_codes()
    items = [f"'{c}'" for c in codes]
    return wrap("  character(len=40), parameter :: reasons(*) = [character(len=40) :: ", items, "]", "    ")


def generate_module(fns):
    L = [HEAD.rstrip("\n"), ""]
    L += reasons_text() + [""]
    L.append("  interface")
    for fn in fns:
        L += c_interface(fn)
    L += ["  end interface", ""]
    L += [f"  public :: {fn.name}" for fn in fns]
    L += ["", "contains", HELPERS.rstrip("\n"), ""]
    for fn in fns:
        L += wrapper(fn) + [""]
    L.append("end module ricemath_datelogic")
    return "\n".join(L) + "\n"


def bad_call(fn):
    """The lines of a block that calls one function with bad values; `ok` is set when it fails."""
    ins, outs, clocks = fn.ordered()
    L = ["    block"]
    decl, call = [], []
    for a in ins + outs + clocks:
        kind, d, cname, ctype = a
        v = "o_" + d
        if kind == "num_in":
            if cname in FLAGS:
                call.append(".false.")
            elif ctype == "int32_t":
                call.append("int(bad, c_int32_t)")
            elif ctype == "double":
                call.append("real(bad, c_double)")
            else:
                call.append("bad")
        elif kind == "text_in":
            call.append("'zz'")
        elif kind == "ints_in":
            call.append("[bad]")
        elif kind == "dt_in":
            call.append("when" if cname in CLOCK else "bad_date")
        elif kind == "diff_in":
            call.append("bad_diff")
        elif kind == "handle_in":
            call.append(f"{ {'rm_settings':'hs','rm_recurrence':'hr','rm_datevalue':'hd','rm_business_calendar':'hb'}[handle_of(fn, cname)] }(k)")
        else:
            decl.append(f"      {declaration(fn, a).replace(', intent(out)', '').replace(', optional', '').replace(', intent(in)', '')[:-len(d)-0].rstrip()}".replace(f":: {d}", f":: {v}") if False else None)
            decl.append(f"      {_out_decl(fn, a, v)}")
            call.append(v)
    decl = [x for x in decl if x]
    L += decl
    if fn.free:
        L = ["    block"]
        call = [f"{ {'rm_settings':'hs','rm_recurrence':'hr','rm_datevalue':'hd','rm_business_calendar':'hb'}[handle_of(fn, fn.args[0][2])] }(k)"]
        L.append("      type(rm_settings) :: dummy_free")
    L += wrap(f"      call {fn.name}(", call + ["stat=st"], ")", "      ")
    L += ["      if (st /= 0) ok = .true.", "    end block"]
    return L


def _out_decl(fn, a, v):
    kind, d, cname, ctype = a
    if kind == "handle_out":
        return f"type({HANDLE_TYPE[ctype]}) :: {v}"
    t = declaration(fn, a).split(", intent(")[0]
    dim = "(12)" if (kind == "num_out" and ctype == "uint32_t") else ""
    if kind == "dt_list_out":
        return f"type(rm_datetime), allocatable :: {v}(:)"
    return f"{t} :: {v}{dim}"


def generate_test(fns):
    L = [
        "! test_errors.f90: one invalid input for each function. Written by tools/gen_fortran.py; do not edit.",
        "! Given an input that the library rejects, when a function is called, then stat is not 0, errmsg",
        "! names the kind and the argument, and the program goes on.",
        "program test_errors",
        "  use, intrinsic :: iso_c_binding",
        "  use ricemath_datelogic",
        "  implicit none",
        "  type(rm_settings) :: hs(2)",
        "  type(rm_recurrence) :: hr(2)",
        "  type(rm_datevalue) :: hd(2)",
        "  type(rm_business_calendar) :: hb(2)",
        "  type(rm_datetime) :: when, bad_date",
        "  type(rm_difference) :: bad_diff",
        "  integer(c_int64_t) :: bads(3), bad",
        "  integer :: st, v, k, checked, failed",
        "  logical :: ok",
        "  character(len=200) :: message",
        "  integer(c_int64_t) :: days",
        "  logical :: found",
        "  bads = [-1_c_int64_t, 1000000_c_int64_t, 2147483647_c_int64_t]",
        "  when = rm_datetime(2040, 2, 29, 12, 0, 0, 0, 0)",
        "  call settings_context_new(hs(1))",
        "  call recurrence_recurrence_new(hr(1))",
        "  call date_set_datevalue_from_utc('Etc/UTC', 0_c_int64_t, hd(1))",
        "  call business_calendar_new(hs(1), hb(1), now=when)",
        "  checked = 0",
        "  failed = 0",
    ]
    skip = 0
    for fn in fns:
        ins, outs, clocks = fn.ordered()
        if fn.free or not any(a[0].endswith("_in") and (a[0] != "dt_in" or a[2] not in CLOCK) for a in fn.args):
            skip += 1
            continue
        L += [
            "  ok = .false.",
            "  do v = 1, 4",
            "    k = 1",
            "    bad = bads(min(v, 3))",
            "    if (v == 4) then",
            "      k = 2",
            "      bad = 0",
            "    end if",
            "    bad_date = rm_datetime(bad, 13, 32, 25, 61, 61, 0, 0)",
            "    bad_diff = rm_difference(0, 0, 0, bad, 0, 0, 0)",
            "    st = 0",
        ]
        L += bad_call(fn)
        L += ["    if (ok) exit", "  end do", "  checked = checked + 1", f"  if (ok .eqv. {'.true.' if fn.name in TOTAL else '.false.'}) then", f"    print '(a)', '{'error' if fn.name in TOTAL else 'no error'}: {fn.name}'", "    failed = failed + 1", "  end if"]
    L += [
        "  ! The process goes on and a valid call still works.",
        "  call calendar_days_in_year(2040_c_int64_t, days)",
        "  if (days /= 366) failed = failed + 1",
        "  ! The caller gets the kind and the argument name.",
        "  call calendar_days_in_month(2040_c_int64_t, 13_c_int64_t, days, stat=st, errmsg=message)",
        "  if (st /= rm_error .or. index(message, 'error: argument none') /= 1) then",
        "    print '(a)', 'wrong message: ' // trim(message)",
        "    failed = failed + 1",
        "  end if",
        "  call calendar_epoch_seconds(rm_datetime(2040, 13, 1, 0, 0, 0, 0, 0), days, stat=st, errmsg=message)",
        "  if (st /= rm_error) failed = failed + 1",
        "  found = .false.",
        "  if (found) failed = failed + 1",
        "  print '(a, i0, a)', 'test_errors: ', checked, ' functions with an invalid input'",
        f"  if (failed /= 0 .or. checked < 100) error stop 'test_errors failed'",
        "end program test_errors",
    ]
    return "\n".join(L) + "\n"


def type_text(fn, a):
    kind, d, cname, ctype = a
    t = declaration(fn, a).split(", intent(")[0]
    return t.replace("character(len=:), allocatable", "character(len=:), allocatable")


def readme_lines(fns):
    lines = []
    for fn in fns:
        ins, outs, clocks = fn.ordered()
        ordered = ins + outs + clocks
        sig = ", ".join([a[1] for a in ordered] + ["[stat]", "[errmsg]"])
        i = "; ".join(f"`{a[1]}` {type_text(fn, a)}" + (" (optional: the clock of the system)" if a in clocks else "") for a in ins + clocks) or "none"
        o = "; ".join(f"`{a[1]}` {type_text(fn, a)}" for a in outs) or "none"
        lines.append(f"- `call {fn.name}({sig})`. Inputs: {i}. Result: {o}.")
    return lines


def build():
    fns = []
    for name, raw, spec, params in gp.build():
        fns.append(Fn(name, raw, spec, params))
    return fns


def main():
    fns = build()
    module, test = generate_module(fns), generate_test(fns)
    readme = README.read_text(encoding="utf-8") if README.exists() else ""
    new_readme = gp.splice(readme, gp.MARK, readme_lines(fns)) if gp.MARK[0] in readme else readme
    if "--check" in sys.argv:
        cur = (OUT.read_text(encoding="utf-8") if OUT.exists() else "", TEST.read_text(encoding="utf-8") if TEST.exists() else "")
        if cur != (module, test) or new_readme != readme:
            print("gen_fortran: fortran/ is not equal to the generated text; run tools/gen_fortran.py")
            return 1
        print(f"gen_fortran: {len(fns)} functions, files are current")
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    TEST.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(module, encoding="utf-8")
    TEST.write_text(test, encoding="utf-8")
    if new_readme != readme:
        README.write_text(new_readme, encoding="utf-8")
    print(f"gen_fortran: {len(fns)} functions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
