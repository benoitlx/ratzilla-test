use std::{cell::RefCell, io, rc::Rc};

#[cfg(not(target_arch = "wasm32"))]
use ratatui::{Frame, restore};

#[cfg(target_arch = "wasm32")]
use ratzilla::{
    backend::webgl2::{FontAtlasData, WebGl2BackendOptions},
    ratatui::{
        Frame, Terminal,
        layout::Alignment,
        style::Color,
        widgets::{Block, Paragraph},
    },
};

#[cfg(target_arch = "wasm32")]
use ratzilla::{CanvasBackend, DomBackend, WebGl2Backend, WebRenderer, event::KeyCode};

#[cfg(not(target_arch = "wasm32"))]
use ratatui::{
    Terminal,
    layout::Alignment,
    style::Color,
    widgets::{Block, Paragraph},
};

#[cfg(not(target_arch = "wasm32"))]
use ratatui::crossterm::event::{self, Event};

#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

#[cfg(not(target_arch = "wasm32"))]
use ratatui::crossterm::event::KeyCode;

/// `beamterm-atlas --check-missing --emoji-font "Maple Mono NF" --font-size 20.0 -r 0x3042..0x30f4 -r 0xff00..0xffef "Maple Mono NF"`
static ATLAS_BYTES: &[u8] = include_bytes!("../bitmap_font.atlas");

fn main() -> io::Result<()> {
    // let webgl2_options = WebGl2BackendOptions::new()
    //     .fallback_glyph("@")
    //     .font_atlas(FontAtlasData::from_binary(ATLAS_BYTES).unwrap());
    // let backend = WebGl2Backend::new_with_options(webgl2_options)?;
    #[cfg(target_arch = "wasm32")]
    let backend = DomBackend::new()?;
    // let backend = CanvasBackend::new()?;

    #[cfg(target_arch = "wasm32")]
    let terminal = Terminal::new(backend)?;

    #[cfg(not(target_arch = "wasm32"))]
    let mut terminal = ratatui::init();

    let counter = Rc::new(RefCell::new(0));

    #[cfg(target_arch = "wasm32")]
    terminal.on_key_event({
        let counter_cloned = counter.clone();
        move |key_event| {
            if key_event.code == KeyCode::Char(' ') {
                let mut counter = counter_cloned.borrow_mut();
                *counter += 1;
            }
        }
    });

    #[cfg(target_arch = "wasm32")]
    terminal.draw_web(move |f| {
        let counter = counter.borrow();
        ui(*counter, f);
    });

    let mut counter = 0;
    #[cfg(not(target_arch = "wasm32"))]
    loop {
        if event::poll(Duration::from_millis(250)).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                if key.code == KeyCode::Char('q') {
                    break;
                } else {
                    counter += 1;
                }
            }
        }
        terminal.draw(|f| {
            ui(counter, f);
        })?;
    }

    #[cfg(not(target_arch = "wasm32"))]
    ratatui::restore();

    Ok(())
}

fn ui(counter: usize, f: &mut Frame) {
    let glyph = if counter % 2 == 0 { "あ" } else { "a" };
    f.render_widget(
        Paragraph::new(format!("{glyph}"))
            .alignment(Alignment::Center)
            .block(Block::bordered().border_style(Color::Yellow)),
        f.area(),
    );
}
