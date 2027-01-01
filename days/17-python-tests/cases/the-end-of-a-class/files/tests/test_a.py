@pytest.mark.requirement("RQ-back-door")
class TestA:
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
@pytest.mark.requirement("RQ-one-door")
def test_opens(): pass
