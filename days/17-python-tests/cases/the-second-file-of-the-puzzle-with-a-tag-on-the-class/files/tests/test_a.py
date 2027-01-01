@pytest.mark.requirement("RQ-back-door")
class TestBackDoor(
    Doors,
):
    NOTE = """
It opens only from inside.
"""

# Somebody must test this.
    def test_opens(self):
        def test_nothing():
            pass

@pytest.mark.requirement("RQ-one-door")
def test_front(): pass
