use app::handset::deals::{span, span_out, Cells};
use app::when::{set, Zone};
use zikaron::json::Value;

fn cells(day: &str, at: [&str; 2], lasts: [&str; 3]) -> Cells {
    Cells { day: day.into(), at: at.map(str::to_string), lasts: lasts.map(str::to_string), ..Cells::default() }
}

#[test]
fn each_window_on_the_form_is_the_one_the_grant_is_signed_with_across_clock_changes_and_years() {
    zikaron_os::set_zone_rules(zikaron_os::Zone::Rule("CET-1CEST,M3.5.0,M10.5.0/3".into())).expect("a zone");
    let mut starts = Vec::new();
    for zone in Zone::ALL {
        set(zone);
        for (day, at, lasts, end) in [
            ("2026-03-29", ["2", "30"], ["1", "", ""], "2026-03-30"),
            ("2026-10-25", ["0", "15"], ["", "3", ""], "2026-10-25"),
            ("2026-12-31", ["23", "59"], ["", "", "2"], "2027-01-01"),
            ("2026-12-30", ["9", "30"], ["45", "6", ""], "2027-02-13"),
        ] {
            let x = span(Some(1_790_000_000), 0, &cells(day, at, lasts));
            assert!(!x.bad(), "{zone:?} {day}: {x:?}");
            let hex = |c: &str| format!("0x{}", c.repeat(32));
            let d = app::grantx::Draft { grantee: format!("0x{}", "11".repeat(20)), work: hex("22"), terms: hex("33"), from: x.from.clone(), to: x.to.clone(), ..Default::default() };
            let signed = app::grantx::window_of(&app::grantx::grant_body(&d).expect("a body")).expect("a window");
            assert_eq!((signed.0.to_string(), signed.1.to_string()), (x.from.clone(), x.to.clone()), "victim: one whose grant is signed for another day than the one on the screen");
            let shown = span_out(&x, Some(signed));
            let part = |side: &str| shown.member(side).and_then(|v| v.member("day")).and_then(Value::as_str).map(str::to_string).unwrap_or_default();
            assert_eq!((part("start").as_str(), part("end").as_str()), (day, end), "{zone:?}");
            starts.push(signed.0);
        }
    }
    let (utc, here) = starts.split_at(4);
    assert_eq!(utc.iter().zip(here).map(|(a, b)| a - b).collect::<Vec<_>>(), [3_600, 7_200, 3_600, 3_600], "the hour typed is the hour here, on either side of a clock change");
}
