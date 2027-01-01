
@pytest.mark.requirement("RQ-one-door")
class TestA:
  class B:
    def test_a(): pass
@pytest.mark.requirement("RQ-one-door")
def test_opens(): pass
