{
    thread_local! {
        static LAST_REPORT: std::cell::Cell<Option<[i32; 7]>> = const { std::cell::Cell::new(None) };
    }
    let speed = f32::from_bits(self.fader_speed.load(Ordering::Relaxed));
    let state = [
        ((speed - 1.0) * 10000.0).round() as i32,
        (self.jog_offset * 10000.0).round() as i32,
        self.beat_grid.as_ref().map_or(0, |g| (g.bpm as f32 * speed * 100.0).round() as i32),
        (self.settings.tempo_range * 10000.0).round() as i32,
        self.fader_synced() as i32,
        self.audio.playing.load(Ordering::Relaxed) as i32,
        (self.screen_mode == ScreenMode::Playback) as i32,
    ];
    LAST_REPORT.with(|last| {
        if last.replace(Some(state)) != Some(state) {
            println!("MICRODECK {:?}", state);
        }
    });
}
