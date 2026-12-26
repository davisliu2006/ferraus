//! Directions and tempo marks in LilyPond.

mod common;
use common::*;
use ferraus_score::lily;
use ferraus_score::model::*;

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
