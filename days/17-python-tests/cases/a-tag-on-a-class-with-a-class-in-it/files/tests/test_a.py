@pytest.mark.requirement("RQ-one-door")
class TestA:
  @pytest.mark.requirement("RQ-back-door")
  class TestB:
    def test_a(): pass
  def test_b(): pass
