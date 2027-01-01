
@pytest.mark.parametrize("a", [
pytest.param(1, marks=pytest.mark.requirement("RQ-one-door"))])
def test_a(a): pass
@pytest.mark.requirement("RQ-one-door")
def test_opens(): pass
