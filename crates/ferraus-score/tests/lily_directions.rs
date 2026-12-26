//! Directions and tempo marks in LilyPond.

mod common;
use common::*;
use ferraus_score::model::*;
use ferraus_score::{lily, musicxml};

fn dir(offset: u32, kind: &str, value: &str) -> Direction {
    Direction { offset, kind: kind.into(), value: value.into(), placement: None }
}

fn flat(l: &str) -> String {
    l.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn dump(name: &str, l: &str) {
    if let Some(dir) = std::env::var_os("FERRAUS_SCORE_DUMP") {
        std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ly")), l).unwrap();
    }
}

#[test]
fn lilypond_writes_pedals_and_hairpins_across_measures() {
    let mut s = score(
        KeySig::major(0),
        TimeSig::new(3, 4),
        true,
        &[&["C4:q"], &["D4:h", "E4:e3", "F4:e3", "G4:e3"], &["A4:h."]],
    );
    let ms = &mut s.parts[0].staves[0].measures;
    ms[0].directions = vec![dir(0, "pedal", "start"), dir(0, "wedge", "crescendo"), dir(DIV, "wedge", "stop")];
    ms[1].directions =
        vec![dir(DIV * 3, "wedge", "stop"), dir(DIV * 2, "wedge", "diminuendo"), dir(DIV, "pedal", "change")];
    ms[2].directions = vec![dir(0, "wedge", "crescendo"), dir(DIV * 3, "pedal", "stop"), dir(DIV * 3, "wedge", "stop")];
    let mut g = ev("C4:e");
    g.grace = true;
    g.duration = 0;
    ms[1].voices[0].events.insert(0, g);
    ms[2].barline = Some("light-heavy".into());

    let l = lily::write(&s);
    let f = flat(&l);
    assert!(f.contains("\\set Staff.pedalSustainStyle = #'bracket"), "{l}");
    assert!(f.contains("c'4\\sustainOn\\< |"), "{l}");
    assert!(f.contains("\\grace { c'8 } d'2\\!\\sustainOff\\sustainOn"), "{l}");
    assert!(f.contains("\\tuplet 3/2 { e'8\\> f'8 g'8 } |"), "{l}");
    assert!(f.contains("a'2.\\!\\< <>\\sustainOff\\! \\bar \"|.\" |"), "{l}");
    dump("directions-write", &l);
}

#[test]
fn lilypond_writes_directions_once_on_an_available_voice() {
    let mut s = score_with(
        KeySig::major(0),
        TimeSig::new(4, 4),
        false,
        vec![
            (Clef::treble(), measures(&[&["C5:w"], &["D5:w"]])),
            (Clef::bass(), measures(&[&["C3:h", "D3:h"], &["E3:h", "F3:h"]])),
        ],
    );
    let st = &mut s.parts[0].staves;
    st[0].measures[0].voices.push(Voice { number: 2, events: vec![ev("E4:w")] });
    st[0].measures[0].directions = vec![dir(0, "wedge", "diminuendo"), dir(DIV * 4, "wedge", "stop")];
    st[1].measures[0].voices = vec![Voice { number: 2, events: vec![ev("C3:h"), ev("D3:h")] }];
    st[1].measures[1].voices.push(Voice { number: 2, events: vec![ev("G2:w")] });
    st[1].measures[0].directions = vec![dir(0, "pedal", "start")];
    st[1].measures[1].directions =
        vec![dir(DIV * 2, "wedge", "crescendo"), dir(DIV * 4, "pedal", "stop"), dir(DIV * 4, "wedge", "stop")];

    let l = lily::write(&s);
    let f = flat(&l);
    assert!(f.contains("c''1\\> | d''1\\! |"), "{l}");
    assert!(f.contains("\\time 4/4 c2\\sustainOn d2 |"), "{l}");
    assert!(f.contains("e2 f2\\< <>\\sustainOff\\! |"), "{l}");
    assert_eq!(l.matches("\\sustainOn").count(), 1, "{l}");
    assert_eq!(l.matches("\\sustainOff").count(), 1, "{l}");
    assert_eq!(l.matches("pedalSustainStyle").count(), 1, "{l}");
    dump("directions-voices-write", &l);
}

#[test]
fn lilypond_ends_hairpins_before_starting_new_ones() {
    let mut s = score(KeySig::major(0), TimeSig::new(4, 4), false, &[&["C4:h", "D4:h"], &["E4:h"]]);
    let ms = &mut s.parts[0].staves[0].measures;
    ms[0].directions =
        vec![dir(0, "wedge", "crescendo"), dir(DIV * 2, "wedge", "diminuendo"), dir(DIV * 2, "wedge", "stop")];
    ms[1].directions = vec![dir(DIV * 2, "wedge", "stop")];
    let l = lily::write(&s);
    let f = flat(&l);
    assert!(f.contains("c'2\\< d'2\\!\\> | e'2 <>\\! \\bar \"\" |"), "{l}");
    dump("directions-incomplete-write", &l);
}

fn direction_summary(s: &Score, staff: usize) -> Vec<(usize, u32, String, String)> {
    let mut out = Vec::new();
    for (mi, m) in s.parts[0].staves[staff].measures.iter().enumerate() {
        for d in &m.directions {
            out.push((mi, d.offset * DIV / s.divisions, d.kind.clone(), d.value.clone()));
        }
    }
    out
}

fn ds(mi: usize, beats: u32, kind: &str, value: &str) -> (usize, u32, String, String) {
    (mi, beats * DIV, kind.into(), value.into())
}

#[test]
fn lilypond_pedals_and_hairpins_round_trip_and_convert() {
    let mut s = score_with(
        KeySig::major(0),
        TimeSig::new(3, 4),
        true,
        vec![
            (Clef::treble(), measures(&[&["C5:q"], &["D5:h", "E5:q"], &["F5+A5:h."]])),
            (Clef::bass(), measures(&[&["C3:q"], &["D3:h."], &["E3:h."]])),
        ],
    );
    let st = &mut s.parts[0].staves;
    st[0].measures[0].directions =
        vec![dir(0, "pedal", "start"), dir(0, "wedge", "crescendo"), dir(DIV, "wedge", "stop")];
    let mut g = ev("C5:e");
    g.grace = true;
    g.duration = 0;
    st[0].measures[1].voices[0].events.insert(0, g);
    st[0].measures[1].directions = vec![dir(0, "pedal", "change"), dir(DIV * 2, "wedge", "diminuendo")];
    st[0].measures[2].directions =
        vec![dir(DIV, "pedal", "change"), dir(DIV * 3, "wedge", "stop"), dir(DIV * 3, "pedal", "stop")];
    st[1].measures[0].voices = vec![Voice { number: 2, events: vec![ev("C3:q")] }];
    st[1].measures[1].voices.push(Voice { number: 2, events: vec![ev("A2:h.")] });
    st[1].measures[0].directions = vec![dir(0, "pedal", "start")];
    st[1].measures[1].directions = vec![dir(0, "pedal", "stop")];

    let l = lily::write(&s);
    let back = lily::read(&l).unwrap();
    let expected = vec![
        ds(0, 0, "pedal", "start"),
        ds(0, 0, "wedge", "crescendo"),
        ds(1, 0, "wedge", "stop"),
        ds(1, 0, "pedal", "change"),
        ds(1, 2, "wedge", "diminuendo"),
        ds(2, 0, "pedal", "change"),
        ds(2, 3, "wedge", "stop"),
        ds(2, 3, "pedal", "stop"),
    ];
    assert_eq!(direction_summary(&back, 0), expected, "{l}");
    assert_eq!(direction_summary(&back, 1), vec![ds(0, 0, "pedal", "start"), ds(1, 0, "pedal", "stop")], "{l}");
    assert!(back.parts[0].staves[0].measures[0].implicit);
    assert_eq!(back.parts[0].staves[0].measures.len(), 3);
    assert!(ferraus_score::check::check(&back, &[]).ok);

    let (x, unsupported) = musicxml::read(&musicxml::write(&s)).unwrap();
    assert!(unsupported.is_empty(), "{unsupported:?}");
    let xl = lily::read(&lily::write(&x)).unwrap();
    assert_eq!(direction_summary(&xl, 0), expected);
    assert_eq!(direction_summary(&xl, 1), direction_summary(&back, 1));

    let (lx, unsupported) = musicxml::read(&musicxml::write(&back)).unwrap();
    assert!(unsupported.is_empty(), "{unsupported:?}");
    assert_eq!(direction_summary(&lx, 0), expected);
    assert_eq!(direction_summary(&lx, 1), direction_summary(&back, 1));
    dump("directions-roundtrip", &l);
}

#[test]
fn lilypond_dynamics_end_hairpins_without_duplicate_stops() {
    let s = lily::read(
        r#"{ \time 3/4 \partial 4 c'4\< | d'4\f e'4\> f'4\!\p |
             g'4\< a'4\mf\! b'4\p\< | c''2 <>\! | }"#,
    )
    .unwrap();
    assert_eq!(
        direction_summary(&s, 0),
        vec![
            ds(0, 0, "wedge", "crescendo"),
            ds(1, 0, "wedge", "stop"),
            ds(1, 1, "wedge", "diminuendo"),
            ds(1, 2, "wedge", "stop"),
            ds(2, 0, "wedge", "crescendo"),
            ds(2, 1, "wedge", "stop"),
            ds(2, 2, "wedge", "crescendo"),
            ds(3, 2, "wedge", "stop"),
        ]
    );
    assert_eq!(s.parts[0].staves[0].measures.len(), 4);
}
