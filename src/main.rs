mod handler;
mod render_frame;
mod services;

use std::io::stdout;

use crossterm::{event::{DisableMouseCapture, EnableMouseCapture}, execute};
use ratatui::{
    DefaultTerminal, 
    layout::Rect, 
    text::Line, 
    widgets::{ScrollbarState, ListState},
};
use anyhow::{Context, Result};

fn main() -> Result<()> {
    let mut terminal = ratatui::init();
    execute!(stdout(), EnableMouseCapture)?;
    let app_result = App::default().run(&mut terminal);
    ratatui::restore();
    execute!(stdout(), DisableMouseCapture)?;
    app_result
}


#[derive(Default)]
pub struct App {
    layout: LayoutCache,
    service_info: Vec<ServiceInfo>,
    services: ScrollbarList,
    search: ScrollbarList,
    search_string: Vec<char>,
    search_to_services_idx: Vec<usize>,
    ui_state: UiMode,
    sort_name_count: usize,
    sort_code_count: usize,
    sort_start_type_count: usize,
    sort_status_count: usize,
    mouse_pos: Option<Button>,
    action_select: Option<Actions>,
    cmd_output_primary: String,
    cmd_output_secondary: String,
    exit: bool,
}

#[derive(Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct ServiceInfo {
    pub names: String,
    pub codes: String,
    pub start_type: String,
    pub status: String,
    pub desc: String,
}

#[derive(Default)]
pub struct ScrollbarList {
    list_state: ListState,
    count_num:Vec<Line<'static>>,
    idx: usize,
    scroll_state: ScrollbarState,
    name_selected: Vec<String>,
    code_selected: Vec<String>,
    idx_selected: Vec<usize>,
}

#[derive(Default)]
pub struct LayoutCache {
    screen_size:Rect,
    chunks_screen: Vec<Rect>,
    chunks_screen_inner: Vec<Rect>,
    chunks_right: Vec<Rect>,
    chunks_actions: Vec<Rect>,
}

#[derive(Default)]
pub enum UiMode {
    #[default]
    Main,
    Search,
    Actions,
}

pub enum Button {
    Button1,
    Button2,
    ButtonStart,
    ButtonStop,
    ButtonAuto,
    ButtonAutoDelayed,
    ButtonManual,
    ButtonDisable,
}

pub enum Actions {
    Start,
    Stop,
    Auto,
    AutoDelayed,
    Manual,
    Disable,
}


impl App {
    fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        self.init();
        while !self.exit {
            let screen_area = get_term_size(terminal);
            self.cache_layout(screen_area);
            terminal.draw(|frame| self.render_frame(frame))?;
            self.handle_events().with_context(|| "handle events failed")?;
        }
        Ok(())
    }

    fn init(&mut self) {
        self.services.list_state.select(Some(0));
        self.search.list_state.select(Some(0));
        self.service_info = services::get_service_metadata();
        self.services.count_num = render_frame::cache_list_numbering(self.service_info.len());
    }
}

fn get_term_size(terminal: &mut DefaultTerminal) -> Rect {
    let size = terminal.size().expect("FATAL: get terminal size failed:");
    Rect::new(0, 0, size.width, size.height)
}