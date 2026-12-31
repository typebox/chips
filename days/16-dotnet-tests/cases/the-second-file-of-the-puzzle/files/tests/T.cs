class Doors
{
    #region Bob's door
    string Name(int n) => $"{(n == 1 ? "front" : "back")} /* door";
    #endregion

    [Fact, Requirement(Rq.OneDoor)]
    public void Opens() { }
}
