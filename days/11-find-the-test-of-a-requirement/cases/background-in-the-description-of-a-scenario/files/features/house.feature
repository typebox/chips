Feature: The house
  @RQ-one-door
  Scenario: in
  Background: b
    Given a door
    @slow
    Examples:
      | door |
      | red |
  @RQ-back-door
  Scenario: out
    Given a door
