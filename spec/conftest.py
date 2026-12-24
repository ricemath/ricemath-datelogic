"""Select scenarios by feature file: spec/run.sh --only calendar/calendar.feature"""

from fnmatch import fnmatch
from pathlib import Path

FEATURES = Path(__file__).resolve().parent / "features"


def pytest_addoption(parser):
    parser.addoption(
        "--only", dest="only_features", action="append", default=[], metavar="PATTERN",
        help="run only the feature files that match, for example "
             "'calendar/*' or 'parsing/edges.feature' (repeatable)")


def pytest_collection_modifyitems(config, items):
    patterns = config.getoption("only_features")
    if not patterns:
        return
    kept, dropped = [], []
    for item in items:
        path = Path(item.function.__scenario__.feature.filename).resolve()
        name = path.relative_to(FEATURES).as_posix()
        (kept if any(fnmatch(name, p) for p in patterns) else dropped).append(item)
    config.hook.pytest_deselected(items=dropped)
    items[:] = kept
