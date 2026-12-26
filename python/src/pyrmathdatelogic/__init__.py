"""pyrmathdatelogic: date logic over the C library of ricemath-datelogic. See the README of the package."""

from ._core import DatelogicError, DateTime, Difference
from ._functions import *  # noqa: F401,F403
from ._functions import __all__ as _function_names
from ._handles import BusinessCalendar, DateValue, Recurrence, Settings

__all__ = [
    "DatelogicError",
    "DateTime",
    "Difference",
    "BusinessCalendar",
    "DateValue",
    "Recurrence",
    "Settings",
    *_function_names,
]
