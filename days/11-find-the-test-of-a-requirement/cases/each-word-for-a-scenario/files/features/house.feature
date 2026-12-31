Feature: The house
  @RQ-one-door
  Example: a
    Given a door
  @RQ-one-door
  Scenario Outline: b
    Given a door
    Examples:
      | door |
      | red |
  @RQ-one-door
  Scenario Template: c
    Given a door
    Scenarios:
      | door |
      | red |
