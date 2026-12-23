use std::time::{Duration, Instant};

use color_eyre::eyre::Result;
use cubegen_core::{HoldStatus, Timer, TimerEvent, TimerPhase};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{Event, KeyCode, KeyEvent},
};

use crate::{
    config::Config,
    input::Input,
    ui::{self, DisplayConfig, Theme},
};

const IDLE_TIME: Duration = Duration::from_secs(1);
const FRAME_TIME: Duration = Duration::from_millis(1000 / 30);

pub enum Message {
    TimerPress(Instant),
    TimerRelease(Instant),
    Tick(Instant),
    Quit,
}

pub struct App {
    timer: Timer,
    display: DisplayConfig,
    theme: Theme,
    running: bool,
    last_time: Option<Duration>,
}

impl App {
    pub fn new(config: Config) -> App {
        App {
            timer: Timer::new(config.timer),
            display: config.display,
            theme: config.theme,
            running: false,
            last_time: None,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        self.running = true;
        let mut input = Input::default();

        while self.running {
            let now = Instant::now();
            terminal.draw(|frame| ui::draw(frame, self, now))?;

            let timeout = self
                .next_deadline(now)
                .map_or(IDLE_TIME, |d| d.saturating_duration_since(Instant::now()));

            let msg = match input.next(timeout)? {
                Some(event) => self.handle_event(event, Instant::now()),
                None => Some(Message::Tick(Instant::now())),
            };

            if let Some(msg) = msg {
                self.update(msg);
            }
        }

        Ok(())
    }

    fn update(&mut self, msg: Message) {
        let event = match msg {
            Message::TimerPress(at) => self.timer.press(at),
            Message::TimerRelease(at) => self.timer.release(at),
            Message::Tick(at) => self.timer.tick(at),
            Message::Quit => {
                self.running = false;
                None
            }
        };
        if let Some(event) = event {
            self.handle_timer_event(event);
        }
    }

    fn handle_event(&self, event: Event, at: Instant) -> Option<Message> {
        match event {
            Event::Key(key) if key.is_press() => self.handle_key_press(key, at),
            Event::Key(key) if key.is_release() && key.code == KeyCode::Char(' ') => {
                Some(Message::TimerRelease(at))
            }
            _ => None,
        }
    }

    fn handle_key_press(&self, key: KeyEvent, at: Instant) -> Option<Message> {
        if self.timer.is_running() {
            return Some(Message::TimerPress(at));
        }

        match key.code {
            KeyCode::Char(' ') => Some(Message::TimerPress(at)),
            KeyCode::Char('q') => Some(Message::Quit),
            _ => None,
        }
    }

    fn handle_timer_event(&mut self, event: TimerEvent) {
        if let TimerEvent::Finished { time, .. } = event {
            self.last_time = Some(time);
        }
    }

    /// When the screen drawn at `drawn_at` next needs updating
    fn next_deadline(&self, drawn_at: Instant) -> Option<Instant> {
        if self.timer.is_running() || self.timer.is_inspecting() {
            Some(Instant::now() + FRAME_TIME)
        } else {
            // Wake up when a hold becomes ready, so its colour changes on time
            self.timer
                .hold_ready_at()
                .filter(|&ready_at| ready_at > drawn_at)
                .or_else(|| self.timer.cooldown_end())
        }
    }

    pub fn timer_phase(&self, now: Instant) -> TimerPhase {
        self.timer.phase(now)
    }

    pub fn hold_status(&self, now: Instant) -> Option<HoldStatus> {
        self.timer.hold_status(now)
    }

    pub fn last_time(&self) -> Option<Duration> {
        self.last_time
    }

    pub fn display(&self) -> &DisplayConfig {
        &self.display
    }

    pub fn theme(&self) -> &Theme {
        &self.theme
    }
}
