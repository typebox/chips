[Fact]
[Requirement("RQ-one-door")]
public void Opens() { }
class C { [Requirement("RQ-one-door")] [Fact] void A() { } [Requirement("RQ-one-door")] [Fact] void B() { } int x; [Requirement("RQ-one-door")] [Fact] void D() { } }
