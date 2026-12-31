#[cfg(test)]
mod tests {
    use chips_tag::requirement;

    #[test]
    #[requirement("RQ-one-door")]
    fn opens_from_inside() {
        assert!(super::opens(super::Side::Inside));
    }
}
