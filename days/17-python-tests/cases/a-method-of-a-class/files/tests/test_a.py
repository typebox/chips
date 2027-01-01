class TestA:
    @staticmethod
    @pytest.mark.requirement("RQ-one-door")
    def test_a(): pass
    def helper(self): pass
    @pytest.mark.requirement("RQ-one-door")
    async def test_b(self): pass
