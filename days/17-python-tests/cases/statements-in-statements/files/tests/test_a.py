if a:
  try:
    with b:
      @pytest.mark.requirement("RQ-one-door")
      def test_opens(): pass
  finally:
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
else:
 @pytest.mark.requirement("RQ-one-door")
 def test_opens(): pass
