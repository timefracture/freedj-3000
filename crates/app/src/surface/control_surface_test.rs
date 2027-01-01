use super::*;
use super::super::config::SurfaceFile;
#[test]
fn midi_controls() {
    let file = SurfaceFile::parse(include_str!("microdeck.toml")).unwrap();
    let mut m = Mapper::new(&file.surface[0], Deck::A);
    for note in 36..=41 {
        assert_eq!(m.note_on(0, note, 127).len(), 1);
        assert_eq!(m.note_off(0, note).len(), usize::from(note == 37));
    }
    for (v,d) in [(1,1),(127,-1)] {
        assert!(matches!(m.cc(0,16,v)[..], [Event::Deck(ControlEvent::BrowseEncoderDelta { delta })] if delta==d));
        assert!(matches!(m.cc(0,17,v)[..], [Event::Deck(ControlEvent::JogDelta { delta, .. })] if delta==d));
    }
    for (v,p) in [(-8192,0.0),(0,0.5),(8191,1.0)] {
        assert!(matches!(m.bend(0,v)[..], [Event::Deck(ControlEvent::TempoFader { position })] if (position-p).abs()<0.001));
    }
}
