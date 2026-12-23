//! The identifiers of TC-MODEL.IDENT-03, read from a file that the
//! project's citation scan leaves out.

// IMP-TEST.IDENTDATA-01: satisfy TC-MODEL.IDENT-03 steps 1, 2 and 4: the identifiers accepted, refused, and their next versions

use reqman_core::ident::Ident;

#[test]
fn tc_model_ident_02() {
    let data = include_str!("data/identifiers.txt");
    for line in data.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let (verdict, rest) = line.split_once(' ').unwrap();
        match verdict {
            "accept" => {
                let parts: Vec<&str> = rest.split(' ').collect();
                let id = Ident::parse(parts[0]).unwrap_or_else(|e| panic!("{}: {e}", parts[0]));
                assert_eq!(id.key.prefix, parts[1]);
                assert_eq!(id.key.subid, parts[2]);
                assert_eq!(id.version, parts[3].parse::<u32>().unwrap());
                assert_eq!(id.to_string(), parts[0], "one spelling");
            }
            "refuse" => assert!(Ident::parse(rest).is_err(), "{rest} must be refused"),
            other => panic!("unknown verdict {other}"),
        }
    }
    for (from, to) in [("01", "02"), ("09", "10"), ("99", "100"), ("100", "101")] {
        let id = Ident::parse(&format!("ABC-X-{from}")).unwrap();
        assert_eq!(id.next().to_string(), format!("ABC-X-{to}"));
    }
}
