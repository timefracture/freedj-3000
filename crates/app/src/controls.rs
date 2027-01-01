// Included in DeckApp::jog_idle in the single-player lab build.
// Keep all deck mutations on the render thread, just like local input.
{
    use std::io::BufRead;
    use std::sync::{OnceLock, Mutex as LabMutex, mpsc as channel};
    static COMMANDS: OnceLock<LabMutex<channel::Receiver<(String, i32)>>> = OnceLock::new();
    let commands = COMMANDS.get_or_init(|| {
        let (tx, rx) = channel::sync_channel(64);
        std::thread::spawn(move || {
            for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                if let Some((kind, value)) = line.split_once(' ') {
                    if let Ok(n) = value.parse::<i32>() {
                        if tx.send((kind.to_owned(), n)).is_err() { break; }
                    }
                }
            }
        });
        LabMutex::new(rx)
    });
    for (kind, n) in commands.lock().unwrap().try_iter().take(64) {
        match kind.as_str() {
            "pitch" => {
                let current = f32::from_bits(self.fader_speed.load(Ordering::Relaxed));
                let delta = 1.0 + n.clamp(-10000, 10000) as f32 / 10000.0 - current;
                self.apply(Event::Deck(ControlEvent::TempoNudge { delta }));
            }
            "jog" => {
                let delta = n.clamp(-24, 24);
                if self.audio.playing.load(Ordering::Relaxed) {
                    // A fast spin should never accumulate more than 8% bend.
                    self.set_jog_offset((self.jog_offset + delta as f32 * 0.002).clamp(-0.08, 0.08));
                } else {
                    self.apply(Event::Deck(ControlEvent::JogDelta { delta, velocity_rpm: 0.0 }));
                }
            }
            "release" => self.jog_until = Some(Instant::now()),
            _ => {}
        }
    }
}
