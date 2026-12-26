"""The four handle types of the C library, as Python objects that free their handle."""

from __future__ import annotations

import contextlib
import datetime
from collections.abc import Mapping
from typing import Any

from . import _core


class Handle:
    """A handle of the C library. `close()` frees it; so do `with` and the end of its life."""

    _FREE = ""
    _ptr: Any = None

    @classmethod
    def _from_ptr(cls, ptr: Any) -> Any:
        obj = object.__new__(cls)
        obj._ptr = ptr
        return obj

    def close(self) -> None:
        """Free the handle. A second call does nothing."""
        if self._ptr is not None:
            _core.call(self._FREE, (self,), closing=True)
            self._ptr = None

    def __enter__(self) -> Any:
        return self

    def __exit__(self, *_exc: object) -> None:
        self.close()

    def __del__(self) -> None:
        with contextlib.suppress(Exception):  # at the end of the process the library can be gone
            self.close()


class Settings(Handle):
    """Settings: language, date order, holidays and working day."""

    _FREE = "settings_context_free"

    def __init__(
        self,
        language: str | None = None,
        us_order: bool | None = None,
        holidays: Mapping[str | datetime.date, str] | None = None,
        working_day: tuple[datetime.time | int, datetime.time | int] | None = None,
    ) -> None:
        from . import _functions as f

        fresh = f.settings_context_new()
        self._ptr, fresh._ptr = fresh._ptr, None
        if language is not None:
            f.settings_set_language(self, language)
        if us_order is not None:
            f.settings_set_date_order(self, int(us_order))
        for day, name in (holidays or {}).items():
            f.settings_context_add_holiday(self, day if isinstance(day, str) else day.isoformat(), name)
        if working_day is not None:
            start, end = (
                v if isinstance(v, int) else v.hour * 3600 + v.minute * 60 + v.second for v in working_day
            )
            f.settings_set_working_day(self, start, end)


class Recurrence(Handle):
    """A recurrence: a frequency, an anchor and bounds."""

    _FREE = "recurrence_recurrence_free"


class DateValue(Handle):
    """A date value: a zone and an instant."""

    _FREE = "date_set_datevalue_free"


class BusinessCalendar(Handle):
    """A business calendar: the holidays and the working week of the settings at a given time."""

    _FREE = "business_calendar_free"


_core.HANDLE_CLASSES.update(
    settings=Settings, recurrence=Recurrence, datevalue=DateValue, business_calendar=BusinessCalendar
)
