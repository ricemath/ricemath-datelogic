"""Steps of the reading-more family: action scripts with the phrases of the scripted cases."""
import pytest

from steps.scripted_cases import *  # noqa: F401,F403  (registers the phrases)
from steps.scripted_cases import Script
from support import adapter


class ReadingScript(Script):
    def result(self):
        if len(self.replies) != len(self.actions):
            message = {"op": "script.run", "zone": self.zone, "actions": self.actions}
            (result,) = adapter.run("reading-more", [message])
            assert result["completed"], result
            self.replies = result["value"]
        return self.replies[-1]


@pytest.fixture
def script():
    return ReadingScript()
