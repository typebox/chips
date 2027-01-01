class TestA:
  class B(TestCase):
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
