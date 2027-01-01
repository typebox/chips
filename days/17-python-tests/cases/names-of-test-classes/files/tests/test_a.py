class Test:
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
class TestA:
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
class Testing:
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
class Tests:
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
class A(TestCase):
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
class A(unittest.TestCase):
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
class A(B, MyTestCase, metaclass=C):
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
class A(
    TestCase,
):
    @pytest.mark.requirement("RQ-one-door")
    def test_opens(): pass
