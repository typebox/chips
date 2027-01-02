import pytest

@pytest.mark.requirement("RQ-one-door")
class TestDoor:
    def test_in(self): pass

    # the other side
    def test_out(self): pass
