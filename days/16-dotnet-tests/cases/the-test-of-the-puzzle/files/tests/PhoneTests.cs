public class PhoneTests
{
    [Fact, Requirement(Rq.OneDoor)]
    public void The_door_opens_from_inside()
    {
        Assert.True(Phone.Opens(Side.Inside));
    }
}
