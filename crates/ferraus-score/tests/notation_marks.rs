//! Notation marks in MusicXML and LilyPond.

mod common;
use common::*;
use ferraus_score::model::*;
use ferraus_score::{lily, musicxml};

fn events(s: &Score) -> Vec<&Event> {
    s.parts[0].staves[0].measures.iter().flat_map(|m| m.voices.iter()).flat_map(|v| v.events.iter()).collect()
}

#[test]
fn arpeggios_round_trip_and_convert_between_formats() {
    let mut s = score(KeySig::major(0), TimeSig::new(4, 4), false, &[&["C4+E4+G4:h", "r:q", "D4:q"], &["F4+A4+C5:w"]]);
    let evs = &mut s.parts[0].staves[0].measures[0].voices[0].events;
    evs[0].arpeggio = true;
    evs[0].articulations.push("accent".into());
    evs[0].dynamic = Some("f".into());
    evs[1].arpeggio = true;
    evs[2].arpeggio = true;
    s.parts[0].staves[0].measures[0]
        .voices
        .push(Voice { number: 2, events: vec![Event { arpeggio: true, ..ev("C3+G3:w") }] });

    let x = musicxml::write(&s);
    assert_eq!(x.matches("<arpeggiate/>").count(), 6, "{x}");
    let l = lily::write(&s);
    assert!(l.contains("<c' e' g'>2->\\arpeggio\\f"), "{l}");
    assert_eq!(l.matches("\\arpeggio").count(), 3, "{l}");

    let (sx, unsupported) = musicxml::read(&x).unwrap();
    assert!(unsupported.is_empty(), "{unsupported:?}");
    let sl = lily::read(&l).unwrap();
    let flags = |s: &Score| events(s).iter().map(|e| e.arpeggio).collect::<Vec<_>>();
    let expected = vec![true, false, true, true, false];
    assert_eq!(flags(&sx), expected);
    assert_eq!(flags(&sl), expected);
    assert_eq!(flags(&lily::read(&lily::write(&sx)).unwrap()), expected);
    assert_eq!(flags(&musicxml::read(&musicxml::write(&sl)).unwrap().0), expected);
    assert_eq!(musicxml::write(&sx), x);
}

#[test]
fn musicxml_arpeggio_on_one_chord_note_marks_the_chord() {
    let s = score(KeySig::major(0), TimeSig::new(4, 4), false, &[&["C4+E4+G4:w"]]);
    let x = musicxml::write(&s);
    let last = x.rfind("      </note>").unwrap();
    let x = format!("{}        <notations><arpeggiate direction=\"up\"/></notations>\n{}", &x[..last], &x[last..]);
    let (back, unsupported) = musicxml::read(&x).unwrap();
    assert!(unsupported.is_empty());
    assert!(events(&back)[0].arpeggio);
    assert_eq!(musicxml::write(&back).matches("<arpeggiate/>").count(), 3);
}

#[test]
fn lilypond_arpeggio_applies_to_the_start_of_a_split_note() {
    let s = lily::read("{ c'2 <e' g'>1\\arpeggio d'2 | }").unwrap();
    let evs = events(&s);
    assert_eq!(evs.iter().map(|e| e.arpeggio).collect::<Vec<_>>(), vec![false, true, false, false]);
    assert!(evs[2].notes[0].tie_stop);
}

#[test]
fn arpeggio_json_is_compatible_with_older_scores() {
    let mut e = ev("C4+E4:q");
    let old = serde_json::to_value(&e).unwrap();
    assert!(old.get("arpeggio").is_none());
    let back: Event = serde_json::from_value(old.clone()).unwrap();
    assert!(!back.arpeggio);
    assert_eq!(serde_json::to_value(&back).unwrap(), old);

    e.arpeggio = true;
    let j = serde_json::to_value(&e).unwrap();
    assert_eq!(j["arpeggio"], true);
    assert_eq!(serde_json::from_value::<Event>(j).unwrap(), e);
    assert_eq!(SCORE_JSON_VERSION, 1);
}
