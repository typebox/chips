@requirement.a("x")
@a.requirement.b
@a(requirement("x"))
@a.requirements("x")
@(requirement("x"))
@a["x"].requirement("x")
@a().requirement("x")
def test_a(): pass
