use selectors::keccak::keccak256;
use selectors::{selector, selector_hex};

#[test]
fn transfer_selector_matches_erc20() {
    assert_eq!(selector_hex("transfer(address,uint256)"), "a9059cbb");
}

#[test]
fn approve_selector_matches_erc20() {
    assert_eq!(selector_hex("approve(address,uint256)"), "095ea7b3");
}

#[test]
fn balance_of_selector_matches_erc20() {
    assert_eq!(selector_hex("balanceOf(address)"), "70a08231");
}

#[test]
fn transfer_from_selector_matches_erc20() {
    assert_eq!(selector_hex("transferFrom(address,address,uint256)"), "23b872dd");
}

#[test]
fn keccak_empty_input_vector() {
    let digest = keccak256(b"");
    let hex: String = digest.iter().map(|byte| format!("{:02x}", byte)).collect();
    assert_eq!(hex, "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470");
}

#[test]
fn selector_returns_first_four_bytes() {
    let digest = keccak256(b"transfer(address,uint256)");
    assert_eq!(selector("transfer(address,uint256)"), [digest[0], digest[1], digest[2], digest[3]]);
}
