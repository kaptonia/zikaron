use zikaron_webunlock::{head, open, seal, Fresh, Head, Refused, CREDENTIAL_MAX, FORM};

const SECRET: [u8; 32] = [0x42; 32];
const BODY: [u8; 32] = [0x5a; 32];

fn who() -> Head {
    Head { credential: b"a passkey's id".to_vec(), input: [0x07; 32] }
}

fn fresh(n: u8) -> Fresh {
    Fresh { salt: [n; 32], nonce: [n; 24] }
}

fn copy() -> Vec<u8> {
    seal("a-product", &SECRET, &who(), &fresh(1), &BODY).expect("sealed")
}

#[test]
fn the_same_secret_opens_it_and_the_head_reads_without_it() {
    let c = copy();
    assert_eq!(open("a-product", &SECRET, &c).expect("opened").bytes(), BODY);
    assert_eq!(head(&c), Ok(who()), "victim: a page that cannot ask the browser for the right passkey");
    assert!(!c.windows(BODY.len()).any(|w| w == BODY), "the body is not in the clear");
    assert_ne!(c, seal("a-product", &SECRET, &who(), &fresh(2), &BODY).expect("sealed"));
}

#[test]
fn another_secret_another_product_or_a_changed_byte_does_not_open_it() {
    let c = copy();
    let mut other = SECRET;
    other[31] ^= 1;
    assert_eq!(open("a-product", &other, &c).err(), Some(Refused::Secret), "victim: whoever holds the browser's data but not the finger");
    assert_eq!(open("another", &SECRET, &c).err(), Some(Refused::Secret), "victim: two products on one address opening each other's copy");
    let front = format!("{FORM}1\n").len() + 2;
    for i in front..c.len() {
        let mut bad = c.clone();
        bad[i] ^= 1;
        assert_eq!(open("a-product", &SECRET, &bad).err(), Some(Refused::Secret), "byte {i}");
    }
}

#[test]
fn a_copy_out_of_shape_and_a_newer_one_are_told_apart() {
    let c = copy();
    for n in 0..c.len() - BODY.len() {
        assert_eq!(open("a-product", &SECRET, &c[..n]).err(), Some(Refused::Shape), "cut to {n}");
    }
    let text = |t: &str| [t.as_bytes(), &c[format!("{FORM}1\n").len()..]].concat();
    assert_eq!(head(&text(&format!("{FORM}2\n"))).err(), Some(Refused::Newer(2)), "victim: one told the copy is damaged when a later version wrote it");
    for bad in ["", "web-unlock", &format!("{FORM}0\n"), &format!("{FORM}+1\n"), &format!("{FORM}\n"), &format!("{FORM}99999999999999999999999\n"), "zikaron-local/2\n"] {
        assert_eq!(head(&text(bad)).err(), Some(Refused::Shape), "{bad:?}");
    }
    let none = Head { credential: Vec::new(), input: [0; 32] };
    let long = Head { credential: vec![1; CREDENTIAL_MAX + 1], input: [0; 32] };
    let most = Head { credential: vec![1; CREDENTIAL_MAX], input: [0; 32] };
    assert_eq!(seal("a-product", &SECRET, &none, &fresh(1), &BODY).err(), Some(Refused::Shape));
    assert_eq!(seal("a-product", &SECRET, &long, &fresh(1), &BODY).err(), Some(Refused::Shape));
    assert_eq!(head(&seal("a-product", &SECRET, &most, &fresh(1), &BODY).expect("sealed")), Ok(most));
}
