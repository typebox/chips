import pytest


@pytest.mark.requirement("RQ-one-door")
class TestFrontDoor:
    def test_opens_from_inside(self):
        assert opens("front", "inside")

    @pytest.mark.requirement("RQ-back-door")
    def test_closes_with_the_back_door(self):
        assert closes_together("front", "back")
