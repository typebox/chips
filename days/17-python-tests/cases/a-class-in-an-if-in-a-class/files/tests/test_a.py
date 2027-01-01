@pytest.mark.requirement("RQ-back-door")
class TestA:
  if a:
    class TestB:
      if b:
        def test_a(): pass
  def test_b(): pass
