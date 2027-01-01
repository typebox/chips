@pytest.mark.requirement("RQ-one-door")
async def test_a(): pass
@pytest.mark.requirement("RQ-one-door")
def test_a(a, b=(1, 2)) -> int: pass
@pytest.mark.requirement("RQ-one-door")
def test_a[T](a: T): pass
@pytest.mark.requirement("RQ-one-door")
def  test_a (
): return 1
