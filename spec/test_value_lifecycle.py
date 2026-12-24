from pytest_bdd import scenarios

from steps.value_lifecycle import *  # noqa: F401,F403  (registers the steps)

scenarios("value-lifecycle")
