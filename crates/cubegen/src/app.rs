use std::time::{Duration, Instant};

use color_eyre::eyre::Result;
use cubegen_core::{InputMode, Timer, TimerConfig, TimerEvent};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode},
};

const IDLE: Duration = Duration::from_secs(1);

#[derive(PartialEq)]
pub enum Message {
    TimerPress(Instant),
    TimerRelease(Instant),
    Tick(Instant),
    Quit,
}

pub struct App {
    timer: Timer,
    running: bool,
}

impl App {
    pub fn new() -> App {
        App {
            timer: Timer::new(TimerConfig {
                input: InputMode::Tap,
                inspection: None,
                cooldown: Duration::ZERO,
            }),
            running: false,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        self.running = true;

        while (self.running) {
            terminal.draw(|frame| {
                frame.render_widget("Hello", frame.area());
            })?;

            let timeout = self
                .next_deadline()
                .map_or(IDLE, |d| d.saturating_duration_since(Instant::now()));

            let msg = if event::poll(timeout)? {
                let event = event::read()?;
                self.handle_event(event, Instant::now())
            } else {
                Some(Message::Tick(Instant::now()))
            };

            if msg == Some(Message::Quit) {
                self.running = false;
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
            Event::Key(key) if key.is_press() && key.code == KeyCode::Char('q') => {
                Some(Message::Quit)
            }
            _ => None,
        }
    }

    fn handle_timer_event(&self, event: TimerEvent) {}

    fn next_deadline(&self) -> Option<Instant> {
        None
    }
}
