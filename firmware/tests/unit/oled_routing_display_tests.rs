use super::routing_amount_bar;

#[test]
fn amount_bar_represents_zero_half_and_full_range() {
    assert_eq!(routing_amount_bar(0), "     ");
    assert_eq!(routing_amount_bar(150), "⣿⣿⣤  ");
    assert_eq!(routing_amount_bar(300), "⣿⣿⣿⣿⣿");
}
