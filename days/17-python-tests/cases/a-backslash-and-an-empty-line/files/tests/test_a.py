@pytest.mark.requirement("RQ-back-door")
class TestA:
    x = 1
\

    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
