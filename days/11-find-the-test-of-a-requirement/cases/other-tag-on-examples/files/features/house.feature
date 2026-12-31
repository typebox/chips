Feature: The house
  @RQ-one-door
  Scenario Outline: in
    Given a <door>
    @slow
    Examples:
      | door |
      | red |
