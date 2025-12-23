mod config;
mod game;
mod tetromino;
mod ui;

use crate::config::Config;
use crate::game::Game;
use crate::ui::draw_ui;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use std::error::Error;
use std::io::stdout;
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn Error>> {
    // 终端初始化
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = ratatui::backend::CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;

    // 游戏初始化，根据终端宽度自适应
    let size = terminal.size()?;
    // 每个格子占2列，左右各留1列边框
    let min_width = Config::default().width;
    let min_height = Config::default().height;
    let usable_width = ((size.width.saturating_sub(2)) / 2) as usize;
    let usable_height = (size.height.saturating_sub(2)) as usize;
    let board_width = usable_width.max(min_width);
    let board_height = usable_height.max(min_height);

    let mut config = Config::default();
    config.width = board_width;
    config.height = board_height;

    let mut game = Game::new(config.clone());
    let tick_rate = Duration::from_millis(config.tick_rate);

    let mut last_tick = Instant::now();

    // 主循环
    'mainloop: loop {
        terminal.draw(|f| {
            draw_ui(&game, f);
        })?;

        // 计算等待时间
        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::from_secs(0));

        // 事件处理
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break 'mainloop,
                    _ => {
                        game.handle_event(key);
                    }
                }
            }
        }

        // tick 处理
        if last_tick.elapsed() >= tick_rate {
            game.tick();
            last_tick = Instant::now();
        }
    }

    // 终端还原
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}
