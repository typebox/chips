@pytest.mark.requirement("RQ-one-door")
class TestA:
  def test_a(): pass
  @pytest.mark.requirement("RQ-back-door")
  class TestB:
    x = 1
