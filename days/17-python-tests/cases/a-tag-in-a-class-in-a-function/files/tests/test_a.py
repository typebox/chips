def a():
  class TestA:
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
