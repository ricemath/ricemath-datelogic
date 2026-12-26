"""The base of the binding: loads the C library, converts values, turns a status into an exception."""

from __future__ import annotations

import contextlib
import ctypes
import dataclasses
import datetime
import sys
from collections.abc import Sequence
from pathlib import Path
from typing import Any, Union

STATUS_NAMES = {1: "null-pointer", 2: "invalid-utf8", 3: "buffer-too-small", 4: "error", 5: "panic"}
EXTRA_REASONS = {-1: "pattern-invalid-regex", -2: "pattern-no-match"}


class DatelogicError(Exception):
    """A call that the library rejects. `kind` names the status, `argument` the argument, `reason` the error code."""

    def __init__(self, kind: str, argument: str | None, reason: str) -> None:
        super().__init__(f"{kind}: argument {argument}: {reason}")
        self.kind = kind
        self.argument = argument
        self.reason = reason


@dataclasses.dataclass(frozen=True)
class DateTime:
    """A date-time that `datetime.datetime` cannot hold (year 0, a year over 9999, an offset of a day or more)."""

    year: int
    month: int = 1
    day: int = 1
    hour: int = 0
    minute: int = 0
    second: int = 0
    offset_seconds: int = 0
    zone_index: int = 0


@dataclasses.dataclass(frozen=True)
class Difference:
    """The seven fields of an interval, for a value that `datetime.timedelta` cannot hold (years, months)."""

    years: int = 0
    months: int = 0
    weeks: int = 0
    days: int = 0
    hours: int = 0
    minutes: int = 0
    seconds: int = 0


DateTimeLike = Union[datetime.datetime, DateTime]
DifferenceLike = Union[datetime.timedelta, Difference]


class _CDateTime(ctypes.Structure):
    _fields_ = [("year", ctypes.c_int64)] + [
        (n, ctypes.c_int32)
        for n in ("month", "day", "hour", "minute", "second", "offset_seconds", "zone_index")
    ]


class _CDifference(ctypes.Structure):
    _fields_ = [
        (n, ctypes.c_int64) for n in ("years", "months", "weeks", "days", "hours", "minutes", "seconds")
    ]


class _CDetail(ctypes.Structure):
    _fields_ = [("kind", ctypes.c_int32), ("argument", ctypes.c_int32), ("reason", ctypes.c_int32)]


def _load() -> Any:
    name = {"win32": "ricemath_datelogic_capi.dll", "darwin": "libricemath_datelogic_capi.dylib"}.get(
        sys.platform, "libricemath_datelogic_capi.so"
    )
    return ctypes.CDLL(str(Path(__file__).resolve().parent / name))


_lib = _load()
HANDLE_CLASSES: dict[str, Any] = {}
_ARGS: Any = None


def _fail(kind: str, argument: str | None, reason: str) -> DatelogicError:
    return DatelogicError(kind, argument, reason)


def clock(value: DateTimeLike | None) -> DateTimeLike:
    """The given time, or the clock of the system (UTC, whole seconds) when the caller leaves it out."""
    if value is None:
        return datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0)
    return value


def _int(value: Any, name: str, bits: int = 64) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise _fail("invalid-argument", name, "not-an-integer")
    if not -(1 << (bits - 1)) <= value < (1 << (bits - 1)):
        raise _fail("invalid-argument", name, "out-of-range")
    return value


def _to_c_datetime(value: Any, name: str) -> _CDateTime:
    if isinstance(value, datetime.datetime):
        if value.microsecond:
            raise _fail("invalid-argument", name, "microsecond-not-zero")
        offset = value.utcoffset()
        seconds = 0 if offset is None else int(offset.total_seconds())
        return _CDateTime(
            value.year, value.month, value.day, value.hour, value.minute, value.second, seconds, 0
        )
    if isinstance(value, DateTime):
        for field in dataclasses.fields(value):
            _int(getattr(value, field.name), name, 64 if field.name == "year" else 32)
        return _CDateTime(**dataclasses.asdict(value))
    raise _fail("invalid-argument", name, "not-a-date-time")


def _from_c_datetime(c: _CDateTime) -> DateTimeLike:
    if 1 <= c.year <= 9999 and c.zone_index == 0 and abs(c.offset_seconds) < 86400:
        with contextlib.suppress(ValueError):  # for example second 60 or hour 24: Python cannot hold it
            zone = datetime.timezone(datetime.timedelta(seconds=c.offset_seconds))
            return datetime.datetime(c.year, c.month, c.day, c.hour, c.minute, c.second, tzinfo=zone)
    return DateTime(c.year, c.month, c.day, c.hour, c.minute, c.second, c.offset_seconds, c.zone_index)


def _to_c_difference(value: Any, name: str) -> _CDifference:
    if isinstance(value, datetime.timedelta):
        if value < datetime.timedelta(0) or value.microseconds:
            raise _fail("invalid-argument", name, "negative-or-microsecond")
        minutes, seconds = divmod(value.seconds, 60)
        hours, minutes = divmod(minutes, 60)
        return _CDifference(0, 0, 0, value.days, hours, minutes, seconds)
    if isinstance(value, Difference):
        return _CDifference(*(_int(getattr(value, f.name), name) for f in dataclasses.fields(value)))
    raise _fail("invalid-argument", name, "not-a-difference")


def _from_c_difference(c: _CDifference) -> DifferenceLike:
    if c.years == c.months == 0:
        with contextlib.suppress(OverflowError):
            return datetime.timedelta(
                weeks=c.weeks, days=c.days, hours=c.hours, minutes=c.minutes, seconds=c.seconds
            )
    return Difference(c.years, c.months, c.weeks, c.days, c.hours, c.minutes, c.seconds)


def _text(value: Any, name: str) -> tuple[Any, int]:
    if not isinstance(value, str):
        raise _fail("invalid-argument", name, "not-a-string")
    try:
        data = value.encode("utf-8")
    except UnicodeEncodeError:
        raise _fail("invalid-utf8", name, "") from None
    return ctypes.cast(ctypes.c_char_p(data), ctypes.POINTER(ctypes.c_uint8)), len(data)


def _error(detail: _CDetail, status: int, raw: tuple[str, ...]) -> DatelogicError:
    index = detail.argument
    argument = raw[index].removesuffix("_length") if 0 <= index < len(raw) else None
    reason = ""
    if status == 4:
        reason = EXTRA_REASONS.get(detail.reason) or (
            _ARGS[1][detail.reason] if 0 <= detail.reason < len(_ARGS[1]) else str(detail.reason)
        )
    return _fail(STATUS_NAMES.get(status, f"status-{status}"), argument, reason)


_CTYPES = {
    "int64_t": ctypes.c_int64,
    "int32_t": ctypes.c_int32,
    "uint32_t": ctypes.c_uint32,
    "size_t": ctypes.c_size_t,
    "double": ctypes.c_double,
}


def _num_in(kind: str, value: Any, arg_name: str) -> Any:
    ctype = kind.split(":")[1]
    if ctype == "double":
        return ctypes.c_double(float(value))
    bits = {"int64_t": 64, "int32_t": 32, "uint32_t": 33, "size_t": 65}[ctype]
    number = _int(value, arg_name, bits)
    if ctype in ("uint32_t", "size_t") and number < 0:
        raise _fail("invalid-argument", arg_name, "out-of-range")
    return _CTYPES[ctype](number)


def _handle_in(handle: Any, arg_name: str, closing: bool) -> Any:
    if getattr(handle, "_ptr", None) is None and not closing:
        raise _fail("closed", arg_name, "handle-is-closed")
    return handle._ptr


def _arg_in(kind: str, arg_name: str, value: Any, closing: bool, keep: list[Any]) -> list[Any]:
    if kind == "text_in":
        return list(_text(value, arg_name))
    if kind == "ints_in":
        numbers = [_int(v, arg_name) for v in value]
        array = (ctypes.c_int64 * len(numbers))(*numbers)
        keep.append(array)
        return [array, len(numbers)]
    if kind == "dt_in":
        return [ctypes.byref(_to_c_datetime(value, arg_name))]
    if kind == "diff_in":
        return [ctypes.byref(_to_c_difference(value, arg_name))]
    if kind == "handle_in":
        return [_handle_in(value, arg_name, closing)]
    return [_num_in(kind, value, arg_name)]


def _cell_out(kind: str) -> Any:
    if kind == "dt_out":
        return _CDateTime()
    if kind == "diff_out":
        return _CDifference()
    if kind == "handle_out":
        return ctypes.c_void_p()
    return _CTYPES[kind.split(":")[1]]() if kind.startswith("num_out") else ctypes.c_int32()


def _arg_out(
    kind: str, arg_name: str, size: int, needed: Any, outs: list[tuple[str, Any]]
) -> list[Any]:
    if kind == "text_out":
        buffer = ctypes.create_string_buffer(size)
        outs.append((kind, buffer))
        return [buffer, ctypes.c_size_t(len(buffer)), ctypes.byref(needed)]
    if kind == "dt_list_out":
        array = (_CDateTime * size)()
        outs.append((kind, array))
        return [array, ctypes.c_size_t(len(array)), ctypes.byref(needed)]
    cell = _cell_out(kind)
    outs.append((kind if kind != "handle_out" else "handle_out:" + arg_name, cell))
    return [ctypes.byref(cell)]


def _result(kind: str, cell: Any, count: int) -> Any:
    if kind == "text_out":
        return cell.raw[:count].decode("utf-8")
    if kind == "dt_list_out":
        return [_from_c_datetime(cell[i]) for i in range(count)]
    if kind == "dt_out":
        return _from_c_datetime(cell)
    if kind == "diff_out":
        return _from_c_difference(cell)
    if kind.startswith("handle_out"):
        return HANDLE_CLASSES[kind.split(":")[1]]._from_ptr(cell.value)
    return bool(cell.value) if kind == "bool_out" else cell.value


def _attempt(
    name: str, spec: Any, args: Sequence[Any], closing: bool, capacity: int, needed: Any
) -> tuple[int, Any, list[tuple[str, Any]]]:
    values = iter(args)
    c_args: list[Any] = []
    outs: list[tuple[str, Any]] = []
    keep: list[Any] = []
    size = max(capacity, needed.value, 1)
    for kind, arg_name, _width in spec:
        if kind.endswith("_in") or kind.startswith("num_in"):
            c_args.extend(_arg_in(kind, arg_name, next(values), closing, keep))
        else:
            c_args.extend(_arg_out(kind, arg_name, size, needed, outs))
    detail = _CDetail()
    c_args.append(ctypes.byref(detail))
    function = getattr(_lib, "rm_datelogic_" + name)
    function.restype = ctypes.c_int32
    return function(*c_args), detail, outs


def call(name: str, args: Sequence[Any], closing: bool = False) -> Any:
    """Call the C function `rm_datelogic_<name>` with Python values; give the outputs as Python values."""
    global _ARGS
    if _ARGS is None:
        from ._functions import REASONS, SPECS

        _ARGS = (SPECS, REASONS)
    spec, raw = _ARGS[0][name]
    needed = ctypes.c_size_t(0)
    status, detail, outs = _attempt(name, spec, args, closing, 256, needed)
    if status == 3 and needed.value:
        status, detail, outs = _attempt(name, spec, args, closing, 0, needed)
    if status != 0:
        raise _error(detail, status, tuple(raw))
    results = [_result(kind, cell, needed.value) for kind, cell in outs]
    return None if not results else results[0] if len(results) == 1 else tuple(results)
