// CDJ playback panel. The existing compact waveform layout reserves this row.
fn hot_delete_id() -> Id { Id::new("microdeck-delete") }

fn draw_hot_cues(ui: &Ui, ctx: &egui::Context, snap: &DeckSnapshot, lay: &Layout, u: f32, out: &mut Vec<Event>) {
    let p = ui.painter();
    let row = lay.panel[0].union(lay.panel[7]);
    let loaded = snap.total_samples > 0;
    let any = snap.hot_cues[..4].iter().any(Option::is_some);
    let now = ctx.input(|i| i.time);
    let armed = loaded && any && ctx.data(|d| d.get_temp::<f64>(hot_delete_id())).unwrap_or(0.0) > now;
    let del = Rect::from_min_max(Pos2::new(lay.page.left() - 3.0*u, row.top()),
                                 Pos2::new(lay.screen.right() - 7.0*u, row.bottom()));
    if tap(ui, del, "microdeck-delete-key").0 && any {
        ctx.data_mut(|d| d.insert_temp(hot_delete_id(), if armed { 0.0 } else { now + 4.0 }));
    }
    p.rect_filled(del, 4.0*u, if armed { RED } else { PANEL_FACE });
    label(ui, del.center(), Align2::CENTER_CENTER, if armed { "X" } else { "DEL" },
          23.0, u, if any { TEXT } else { DIM });

    for i in 0..4 {
        let r = lay.panel[2*i].union(lay.panel[2*i+1]);
        let slot = i as u8;
        let cue = snap.hot_cues[i];
        let resp = ui.interact(r, Id::new(("microdeck-pad", i)), egui::Sense::drag());
        let quick = crate::screen::same_frame_tap(ui, r);
        if loaded && (resp.drag_started() || quick) {
            if armed {
                ctx.data_mut(|d| d.remove::<f64>(hot_delete_id()));
                if cue.is_some() {
                    out.push(Event::Deck(ControlEvent::HotCueDelete { slot }));
                }
            } else if cue.is_some() {
                out.push(Event::Deck(ControlEvent::HotCueTrigger { slot, held: true }));
            } else {
                out.push(Event::Deck(ControlEvent::HotCueSet { slot }));
            }
        }
        if resp.drag_stopped() || quick {
            out.push(Event::Deck(ControlEvent::HotCueRelease { slot }));
        }

        let accent = if armed { RED } else { snap.hot_color(i, CUE_GREEN) };
        let face = if resp.is_pointer_button_down_on() { KEY_LIT }
                   else if cue.is_some() { accent.gamma_multiply(0.28) } else { PANEL_FACE };
        p.rect_filled(r, 4.0*u, face);
        if let Some(pos) = cue {
            p.rect_filled(Rect::from_min_size(r.min, Vec2::new(8.0*u, r.height())), 0.0, accent);
            let tenths = pos * 10 / (snap.sample_rate as u64 * snap.channels as u64).max(1);
            let time = format!("{:02}:{:02}.{}", tenths/600, tenths/10%60, tenths%10);
            label(ui, r.center() + Vec2::new(31.0*u, 0.0), Align2::CENTER_CENTER,
                  if armed { "DELETE" } else { &time }, 25.0, u, TEXT);
        }
        let x = if cue.is_some() { r.left()+43.0*u } else { r.center().x };
        label(ui, Pos2::new(x, r.center().y), Align2::CENTER_CENTER,
              (b'A'+slot) as char, 38.0, u, if loaded { TEXT } else { DIM });
    }
}

fn deck_return(ui: &Ui, lay: &Layout, u: f32, page: TopScreen, out: &mut Vec<Event>) {
    let r = Rect::from_center_size(lay.screen.min + Vec2::new(1190.0, 45.0) * u, Vec2::new(160.0, 76.0) * u);
    ui.painter().rect_filled(r, 3.0, Color32::from_rgb(26, 68, 102));
    label(ui, r.center(), Align2::CENTER_CENTER, "DECK", 26.0, u, TEXT);
    if tap(ui, r, "md-return").0 { out.push(Event::Ui(UiEvent::Screen(page))); }
}

// On playback the labelled tile is a shortcut to the loaded medium.
// Preserve the current list and cursor when it is already the right one.
fn browse_medium(loaded: Tile, current: Tile, out: &mut Vec<Event>) {
    if loaded.kind == crate::browser::SourceTile::None {
        out.push(Event::Ui(UiEvent::Screen(TopScreen::Source)));
    } else if loaded.kind == current.kind && loaded.badge == current.badge {
        out.push(Event::Ui(UiEvent::Screen(TopScreen::Browse)));
    } else {
        // SOURCE preselects the medium that holds the playing track.
        out.push(Event::Ui(UiEvent::Screen(TopScreen::Source)));
        out.push(Event::Deck(ControlEvent::Load));
    }
}

#[cfg(test)]
#[test]
fn medium_selection_shortcuts() {
    use crate::browser::SourceTile::*;
    let tile = |kind| Tile { kind, badge: Option::None };
    for kind in [Folder, Usb, Link, Catalog] {
        let mut events = Vec::new();
        browse_medium(tile(kind), tile(kind), &mut events);
        assert!(matches!(events.as_slice(), [Event::Ui(UiEvent::Screen(TopScreen::Browse))]));
    }
    let mut events = Vec::new();
    browse_medium(tile(Folder), tile(Link), &mut events);
    assert!(matches!(events.as_slice(), [Event::Ui(UiEvent::Screen(TopScreen::Source)), Event::Deck(ControlEvent::Load)]));
}
