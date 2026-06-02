//! The standard premium layout must be D4-invariant and have the textbook
//! square counts.

use scrabble_support::canon::d4_images;
use scrabble_support::params::Params;
use scrabble_support::premium::Premiums;

#[test]
fn premium_masks_are_d4_invariant() {
    let p = Params::standard();
    let prem = Premiums::standard();
    for mask in [prem.tw, prem.dw, prem.tl, prem.dl] {
        for img in d4_images(&p, &mask) {
            assert_eq!(img, mask, "premium mask must be fixed by every D4 element");
        }
    }
}

#[test]
fn premium_counts_match_standard_board() {
    let prem = Premiums::standard();
    assert_eq!(prem.tw.popcount(), 8, "8 triple-word squares");
    assert_eq!(prem.dw.popcount(), 17, "16 double-word + centre star");
    assert_eq!(prem.tl.popcount(), 12, "12 triple-letter squares");
    assert_eq!(prem.dl.popcount(), 24, "24 double-letter squares");
}
