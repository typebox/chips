if a:
  @pytest.mark.requirement("RQ-back-door")
  class TestA:
      @pytest.mark.requirement("RQ-one-door")
      def test_opens(): pass
 def test_b(): pass
