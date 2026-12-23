//! Space bar releases on Windows. Some terminals send a release right after each press, and
//! key repeats arrive as presses, so while space is held we ask the OS for its real state.

use std::{
    io, thread,
    time::{Duration, Instant},
};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

const WATCH_INTERVAL: Duration = Duration::from_millis(1);

#[derive(Default)]
pub struct Input {
    watching: bool,
}

impl Input {
    pub fn next(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        let deadline = Instant::now() + timeout;

        loop {
            if self.take_release(space_is_down()) {
                return Ok(Some(Event::Key(KeyEvent::new_with_kind(
                    KeyCode::Char(' '),
                    KeyModifiers::NONE,
                    KeyEventKind::Release,
                ))));
            }

            let remaining = deadline.saturating_duration_since(Instant::now());
            // poll() on Windows only has ~16ms resolution. sleep in short bursts instead
            let wait = if self.watching {
                Duration::ZERO
            } else {
                remaining
            };

            if event::poll(wait)? {
                let event = event::read()?;
                if self.accept(&event, space_is_down()) {
                    return Ok(Some(event));
                }
            } else if remaining.is_zero() || !self.watching {
                return Ok(None);
            } else {
                thread::sleep(WATCH_INTERVAL.min(remaining));
            }
        }
    }

    fn take_release(&mut self, space_down: bool) -> bool {
        let released = self.watching && !space_down;
        if released {
            self.watching = false;
        }
        released
    }

    fn accept(&mut self, event: &Event, space_down: bool) -> bool {
        let Event::Key(key) = event else {
            return true;
        };
        if key.code != KeyCode::Char(' ') {
            return true;
        }
        if self.watching {
            return false;
        }
        // Not down locally (ex. over SSH) so we only get the terminal's own events
        self.watching = key.is_press() && space_down;
        true
    }
}

#[cfg(windows)]
fn space_is_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_SPACE};

    let state = unsafe { GetAsyncKeyState(i32::from(VK_SPACE)) };
    state < 0
}

#[cfg(not(windows))]
fn space_is_down() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn space(kind: KeyEventKind) -> Event {
        Event::Key(KeyEvent::new_with_kind(
            KeyCode::Char(' '),
            KeyModifiers::NONE,
            kind,
        ))
    }

    #[test]
    fn ignores_fake_releases() {
        let mut input = Input::default();

        assert!(input.accept(&space(KeyEventKind::Press), true));
        for _ in 0..3 {
            assert!(!input.accept(&space(KeyEventKind::Release), true));
            assert!(!input.accept(&space(KeyEventKind::Press), true));
            assert!(!input.take_release(true));
        }

        assert!(input.take_release(false));
        assert!(!input.take_release(false));
        assert!(input.accept(&space(KeyEventKind::Press), true));
    }

    #[test]
    fn falls_back_to_terminal() {
        let mut input = Input::default();

        assert!(input.accept(&space(KeyEventKind::Press), false));
        assert!(!input.take_release(false));
        assert!(input.accept(&space(KeyEventKind::Release), false));
    }

    #[test]
    fn passes_other_keys() {
        let mut input = Input::default();
        let q = Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));

        assert!(input.accept(&space(KeyEventKind::Press), true));
        assert!(input.accept(&q, true));
    }
}
