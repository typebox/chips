Feature: The house
  Scenario Outline: in
    Given a <door>
  @slow

  @fast @RQ-one-door
    Scenarios:
      | door |
      | red |
