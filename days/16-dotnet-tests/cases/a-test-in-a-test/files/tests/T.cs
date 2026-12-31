[Fact]
[Requirement("RQ-one-door")]
void A()
{
    [Fact]
    [Requirement("RQ-back-door")]
    void B() { }
}
