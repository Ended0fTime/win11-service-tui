use crate::{App, Button, UiMode};
use ratatui::{
    Frame, 
    layout::{Alignment, Constraint, Layout, Rect, Spacing}, 
    style::{Color::{self, Rgb}, Style, Stylize}, 
    symbols::{border, merge::MergeStrategy}, 
    text::{Line, Span}, 
    widgets::{Block, Borders, List, Padding, Paragraph, Scrollbar, ScrollbarOrientation, Wrap},
};


// Colour declaration
const CLR_LIGHT_YELLOW: Color = Rgb(255, 238, 0);
const CLR_WHITE: Color = Rgb(255, 255, 255);
const CLR_BLACK: Color = Rgb(0, 0, 0);
const CLR_GREEN: Color = Rgb(38, 255, 38);

const BTN_TEL: Color = CLR_WHITE;
const BTN_TEL_ON: Color = CLR_WHITE;
const BTN_RESET: Color = CLR_WHITE;
const ALL_BORDERS: Color = CLR_WHITE;
const BG_SEARCHLIST: Color = CLR_LIGHT_YELLOW;
const FG_SEARCHLIST: Color = CLR_BLACK;
const FG_SEARCHBAR: Color = CLR_WHITE;
const BDR_SEARCHBAR: Color = CLR_WHITE;
const FG_BTN_EXE: Color = CLR_WHITE;
const BDR_BTN_EXE: Color = CLR_WHITE;
const FG_ON_BTN_EXE: Color = CLR_GREEN;
const BDR_ON_BTN_EXE: Color = CLR_GREEN;

// Const Values
const SCREEN_WIDTH_MIN:u16 = 20;
const SCREEN_HEIGHT_MIN:u16 = 25;

impl App {    
    pub fn cache_layout(&mut self, area: Rect) {        
        let chunks_main = calc_layout_main_horizontal(area);
        let chunks_left = calc_layout_main_vertical(chunks_main[0]);
        let chunks_left_upper = calc_layout_left_upper(chunks_left[0]);
        let chunks_left_lower = calc_layout_left_lower(chunks_left[1]);
        let chunks_right = calc_layout_right(chunks_main[1]);

        self.layout.screen_size = area;     // Entire screen area size
        self.layout.chunks_screen = vec![
            chunks_main[1], 
            chunks_left[0], 
            chunks_left[1]
        ];
        self.layout.chunks_screen_inner = vec![
            Block::bordered().borders(Borders::TOP | Borders::BOTTOM).inner(chunks_left_upper[1]), 
            Block::bordered().borders(Borders::TOP | Borders::BOTTOM).inner(chunks_left_upper[2]), 
            Block::bordered().borders(Borders::TOP | Borders::BOTTOM).inner(chunks_left_upper[3]), 
            Block::bordered().borders(Borders::TOP | Borders::BOTTOM).inner(chunks_left_upper[4]), 
            Block::bordered().borders(Borders::TOP | Borders::BOTTOM | Borders::RIGHT).inner(chunks_left_upper[5]), 
            Block::bordered().inner(chunks_left_lower[0]), 
            Block::bordered().inner(chunks_left_lower[1]),
            Block::bordered().inner(chunks_left_lower[2]),
        ];
        self.layout.chunks_right = chunks_right;
    }


    pub fn render_frame(&mut self, frame: &mut Frame) {
        let screen_width_check:bool = self.layout.screen_size.width < SCREEN_WIDTH_MIN;
        let screen_height_check:bool = self.layout.screen_size.height < SCREEN_HEIGHT_MIN;
        if screen_width_check || screen_height_check {
            self.render_too_small(frame);
        }
        else {
            match self.ui_state {
                UiMode::Search => {
                    self.render_main(frame);
                    self.render_search(frame);
                    self.render_left_lower(frame);
                    self.render_cmd_output(frame);
                }
                UiMode::Actions => {
                    self.render_main(frame);
                    self.render_left_upper(frame);
                    self.render_action_select(frame);
                    self.render_cmd_output(frame);
                }
                UiMode::Main => {
                    self.render_main(frame);
                    self.render_left_upper(frame);
                    self.render_left_lower(frame);
                    self.render_cmd_output(frame);
                }
            }
        }
    }


    fn render_too_small(&mut self, frame: &mut Frame) {
        let screen_area = self.layout.screen_size;
        let main_layout = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ]).split(screen_area);

        let black_block = Block::new().bg(CLR_BLACK);
        let too_small_para = Paragraph::new("terminal is too small. Please enlarge")
            .fg(CLR_WHITE)
            .bold()
            .centered();
        frame.render_widget(black_block, screen_area);
        frame.render_widget(too_small_para, main_layout[1]);
    }


    fn render_search(&mut self, frame: &mut Frame) {
        let screen_area = Block::bordered().borders(Borders::RIGHT).inner(self.layout.chunks_screen[1]);
        let usable_layout = calc_layout_search(screen_area);

        let search_list = List::new(self.search.name_selected.iter().map(String::as_str))
            .block(Block::new()
            .padding(Padding{left: 0, right: 0, top: 1, bottom: 1}))
            .highlight_style(Style::default().bg(BG_SEARCHLIST).fg(FG_SEARCHLIST).bold());
        let service_start_type = self.search_to_services_idx
            .iter()
            .filter_map(|&idx| self.service_info.get(idx))
            .map(|serv| serv.start_type.clone())
            .map(|s| format!(" {}", s));
        let service_status = self.search_to_services_idx
            .iter()
            .filter_map(|&idx| self.service_info.get(idx))
            .map(|serv| serv.status.clone())
            .map(|s| format!(" {}", s));

        let searchbar_content: String = self.search_string.iter().collect();
        let searchbar = Paragraph::new(searchbar_content) 
            .fg(FG_SEARCHBAR).bold().centered()
            .block(Block::bordered().border_style(Style::default().fg(BDR_SEARCHBAR)));
        let list_services_count = List::new(self.search.count_num.clone())
            .block(Block::new()
            .padding(Padding{left: 0, right: 0, top: 1, bottom: 1}));
        let list_status = List::new(service_status)
            .block(Block::new()
            .padding(Padding{left: 0, right: 0, top: 1, bottom: 1}))
            .highlight_style(Style::default().bg(CLR_LIGHT_YELLOW).fg(CLR_BLACK).bold());
        let list_start_type = List::new(service_start_type)
            .block(Block::new()
            .padding(Padding{left: 0, right: 0, top: 1, bottom: 1}))
            .highlight_style(Style::default().bg(CLR_LIGHT_YELLOW).fg(CLR_BLACK).bold());

        self.search.scroll_state = self.search.scroll_state
            .position(self.search.idx)
            .content_length(self.search.count_num.len());
        let scrollbar = Scrollbar::default()
            .orientation(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("▲"))
            .end_symbol(Some("▼"));

        let defaulterr = "No info given.";
        let mut service_code = String::new();
        let mut service_desc = String::new();
        if !self.search_to_services_idx.is_empty() {
            let idx = self.search_to_services_idx[self.search.idx];
            service_code = self.service_info
                .iter()
                .map(|serv| serv.codes.clone())
                .nth(idx)
                .unwrap_or(defaulterr.to_owned());
            service_desc = self.service_info
                .iter()
                .map(|serv| serv.desc.clone())
                .nth(idx)
                .unwrap_or(defaulterr.to_owned());
        }
        
        let para_service_code = Line::from(format!(" {} ", service_code))
            .fg(CLR_BLACK)
            .bg(CLR_WHITE)
            .bold();
        let para_details_desc = Paragraph::new(
            Span::styled(service_desc, Style::default().fg(CLR_WHITE)))
            .wrap(Wrap {trim: true}); 
        
        frame.render_widget(searchbar, usable_layout[0]);
        frame.render_stateful_widget(list_services_count, usable_layout[1], &mut self.search.list_state);
        frame.render_stateful_widget(search_list, usable_layout[2], &mut self.search.list_state);
        frame.render_stateful_widget(list_status, usable_layout[3], &mut self.search.list_state);
        frame.render_stateful_widget(list_start_type, usable_layout[4], &mut self.search.list_state);
        frame.render_stateful_widget(scrollbar, usable_layout[5], &mut self.search.scroll_state);
        frame.render_widget(para_service_code,self.layout.chunks_screen_inner[5]);
        frame.render_widget(para_details_desc,self.layout.chunks_screen_inner[6]);
    }


    fn render_action_select(&mut self, frame: &mut Frame) {
        let screen_area = self.layout.chunks_screen[2];
        self.layout.chunks_actions = calc_layout_actions(screen_area);

        let para_title = Line::from("Select action to execute:");
        let mut button_start = create_button(String::from("1.Start"), FG_BTN_EXE, BDR_BTN_EXE);
        let mut button_stop = create_button(String::from("2.Stop"), FG_BTN_EXE, BDR_BTN_EXE);
        let mut button_auto = create_button(String::from("3.Auto"), FG_BTN_EXE, BDR_BTN_EXE);
        let mut button_auto_delayed = create_button(String::from("4.Auto (Delayed)"), FG_BTN_EXE, BDR_BTN_EXE);
        let mut button_manual = create_button(String::from("5.Manually Triggered"), FG_BTN_EXE, BDR_BTN_EXE);
        let mut button_disable = create_button(String::from("6.Disable"), FG_BTN_EXE, BDR_BTN_EXE);

        // Color management based on events
        match self.mouse_pos {
            Some(Button::ButtonStart) => {
                button_start = create_button("1.Start".to_string(), FG_ON_BTN_EXE, BDR_ON_BTN_EXE).bold();
            }
            Some(Button::ButtonStop) => {
                button_stop = create_button("2.Stop".to_string(), FG_ON_BTN_EXE, BDR_ON_BTN_EXE).bold();
            }
            Some(Button::ButtonAuto) => {
                button_auto = create_button("3.Auto".to_string(), FG_ON_BTN_EXE, BDR_ON_BTN_EXE).bold();
            }
            Some(Button::ButtonAutoDelayed) => {
                button_auto_delayed = create_button("4.Auto (Delayed)".to_string(), FG_ON_BTN_EXE, BDR_ON_BTN_EXE).bold();
            }
            Some(Button::ButtonManual) => {
                button_manual = create_button("5.Manually Triggered".to_string(), FG_ON_BTN_EXE, BDR_ON_BTN_EXE).bold();
            }
            Some(Button::ButtonDisable) => {
                button_disable = create_button("6.Disable".to_string(), FG_ON_BTN_EXE, BDR_ON_BTN_EXE).bold();
            }
            _ => {}
        }

        frame.render_widget(para_title, self.layout.chunks_actions[0]);
        frame.render_widget(button_start, self.layout.chunks_actions[1]);
        frame.render_widget(button_stop, self.layout.chunks_actions[2]);
        frame.render_widget(button_auto, self.layout.chunks_actions[3]);
        frame.render_widget(button_auto_delayed, self.layout.chunks_actions[4]);
        frame.render_widget(button_manual, self.layout.chunks_actions[5]);
        frame.render_widget(button_disable, self.layout.chunks_actions[6]);
    }


    fn render_main(&mut self, frame: &mut Frame) {
        // Outer frames
        let title = Line::from(" Win11 Service TUI ").fg(CLR_WHITE).italic();
        let keybind_guide = Line::from(" <Q>Exit <E/Enter>Select <R>Remove <F>Find <A>Actions <Z-V>Sort").fg(CLR_WHITE).italic().centered();
        let block_left_upper = Block::bordered()
            .border_set(border::PLAIN)
            .border_style(Style::default().fg(ALL_BORDERS))
            .title(title)
            .merge_borders(MergeStrategy::Exact);
        let block_left_lower = Block::bordered()
            .border_set(border::PLAIN)
            .border_style(Style::default().fg(ALL_BORDERS))
            .merge_borders(MergeStrategy::Exact)
            .title_bottom(keybind_guide);
        let block_right = Block::bordered()
            .border_set(border::PLAIN)
            .border_style(Style::default().fg(ALL_BORDERS))
            .merge_borders(MergeStrategy::Exact);

        let content_header_right = Paragraph::new(
            Line::from("Select batch of services to disable.")
                .fg(CLR_WHITE).bold().italic())
            .wrap(Wrap {trim: true})
            .centered()
            .block(Block::new().padding(Padding::new(1, 1, 4, 0)));
        let mut button1 = create_button("1.Telemetry".to_string(), CLR_WHITE, BTN_TEL);
        let mut button2 = create_button("2.Clear".to_string(), CLR_WHITE, BTN_RESET);

        // Color management based on events
        match self.mouse_pos {
            Some(Button::Button1) => {
                button1 = create_button("1.Telemetry".to_string(), CLR_WHITE, BTN_TEL_ON).bold();
            }
            Some(Button::Button2) => {
                button2 = create_button("2.Clear".to_string(), CLR_WHITE, BTN_RESET).bold();
            }
            _ => {}
        }

        let list_selected_title = Paragraph::new("Services Selected: ")
            .block(Block::new()
            .padding(Padding{left: 2, right: 0, top: 2, bottom: 0}));
        let list_selected= List::new(self.services.name_selected.iter().map(String::as_str))
            .block(Block::new()
            .padding(Padding{left: 2, right: 0, top: 0, bottom: 0}))
            .highlight_style(Style::default().bg(CLR_WHITE).fg(CLR_WHITE).bold());

        frame.render_widget(block_right,self.layout.chunks_screen[0]);
        frame.render_widget(block_left_upper,self.layout.chunks_screen[1]);
        frame.render_widget(block_left_lower,self.layout.chunks_screen[2]);

        frame.render_widget(content_header_right,self.layout.chunks_right[0]);
        frame.render_widget(button1,self.layout.chunks_right[1]);
        frame.render_widget(button2,self.layout.chunks_right[2]);

        frame.render_widget(list_selected_title,self.layout.chunks_right[4]);
        frame.render_widget(list_selected,self.layout.chunks_right[5]);
    }


    fn render_left_upper(&mut self, frame: &mut Frame) {
        let service_names = self.service_info
            .iter()
            .map(|serv| serv.names.clone());
        let service_start_type = self.service_info
            .iter()
            .map(|serv| serv.start_type.clone())
            .map(|s| format!(" {}", s));
        let service_status = self.service_info
            .iter()
            .map(|serv| serv.status.clone())
            .map(|s| format!(" {}", s));

        let list_services_count = List::new(self.services.count_num.clone())
            .block(Block::new()
            .padding(Padding{left: 0, right: 0, top: 1, bottom: 1}));
        let list_services = List::new(service_names)
            .block(Block::new()
            .padding(Padding{left: 0, right: 0, top: 1, bottom: 1}))
            .highlight_style(Style::default().bg(CLR_LIGHT_YELLOW).fg(CLR_BLACK).bold());
        let list_start_type = List::new(service_start_type)
            .block(Block::new()
            .padding(Padding{left: 0, right: 0, top: 1, bottom: 1}))
            .highlight_style(Style::default().bg(CLR_LIGHT_YELLOW).fg(CLR_BLACK).bold());
        let list_status = List::new(service_status)
            .block(Block::new()
            .padding(Padding{left: 0, right: 0, top: 1, bottom: 1}))
            .highlight_style(Style::default().bg(CLR_LIGHT_YELLOW).fg(CLR_BLACK).bold());
        self.services.scroll_state = self.services.scroll_state
            .position(self.services.idx)
            .content_length(self.services.count_num.len());
        let scrollbar = Scrollbar::default()
            .orientation(ScrollbarOrientation::VerticalRight)
            .begin_symbol(Some("▲"))
            .end_symbol(Some("▼"));

        frame.render_stateful_widget(list_services_count,self.layout.chunks_screen_inner[0], &mut self.services.list_state);
        frame.render_stateful_widget(list_services,self.layout.chunks_screen_inner[1], &mut self.services.list_state);
        frame.render_stateful_widget(list_start_type,self.layout.chunks_screen_inner[2], &mut self.services.list_state);
        frame.render_stateful_widget(list_status,self.layout.chunks_screen_inner[3], &mut self.services.list_state);
        frame.render_stateful_widget(scrollbar, self.layout.chunks_screen_inner[4], &mut self.services.scroll_state);
    }


    fn render_left_lower(&self, frame: &mut Frame) {
        let defaulterr = "No info given.";
        let service_code = self.service_info
            .iter()
            .map(|serv| serv.codes.clone())
            .nth(self.services.idx)
            .unwrap_or(defaulterr.to_owned());
        let service_desc = self.service_info
            .iter()
            .map(|serv| serv.desc.clone())
            .nth(self.services.idx)
            .unwrap_or(defaulterr.to_owned());

        let para_service_code = Line::from(format!(" {} ", service_code))
            .fg(CLR_BLACK)
            .bg(CLR_WHITE)
            .bold();
        let para_service_desc = Paragraph::new(
            Span::styled(service_desc, Style::default().fg(CLR_WHITE)))
            .wrap(Wrap {trim: true}); 



        frame.render_widget(para_service_code,self.layout.chunks_screen_inner[5]);
        frame.render_widget(para_service_desc,self.layout.chunks_screen_inner[6]);
    }


    fn render_cmd_output(&self, frame: &mut Frame) {
        let cmd_out = Paragraph::new(vec![
            Line::from(self.cmd_output_primary.as_str().white().italic()), 
            Line::from(self.cmd_output_secondary.as_str().white().italic()), 
            ])
            .wrap(Wrap {trim: true}); 

        frame.render_widget(cmd_out, self.layout.chunks_screen_inner[7]);    
    }
}


fn create_button(content: String, content_color:Color, border_color: Color) -> Paragraph<'static>{
    Paragraph::new(
        Line::from(content.fg(content_color).italic())
        .centered()).block(Block::bordered().border_style(Style::default().fg(border_color))
    )
}

pub fn cache_list_numbering(vec_len: usize)-> Vec<Line<'static>> {
    let mut serv_count_num: Vec<Line> = Vec::with_capacity(vec_len);
    for i in 1..=vec_len {
        let line = Line::from(vec![i.to_string().into(), ". ".into()]).alignment(Alignment::Right);
        serv_count_num.push(line);
    }
    serv_count_num
}

fn calc_layout_main_horizontal(area: Rect) -> Vec<Rect> {
    Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Ratio(1, 3),
    ]).spacing(Spacing::Overlap(1)).split(area).to_vec()
}

fn calc_layout_main_vertical(chunk: Rect) -> Vec<Rect> {
    Layout::vertical([
        Constraint::Ratio(1, 2),
        Constraint::Fill(1),
    ]).spacing(Spacing::Overlap(1)).split(chunk).to_vec()
}

fn calc_layout_left_upper(chunk: Rect) -> Vec<Rect> {
    Layout::horizontal([
        Constraint::Ratio(1, 20),   //margin
        Constraint::Length(5),
        Constraint::Ratio(6, 10),
        Constraint::Ratio(2, 10),
        Constraint::Ratio(2, 10),
        Constraint::Length(3),
        Constraint::Length(2),      //margin
    ]).split(chunk).to_vec()
}

fn calc_layout_left_lower(chunk: Rect) -> Vec<Rect> {
    let vertical_layout = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ]).split(chunk);
    let mut horizontal_layout = Vec::with_capacity(4);
    for i in 1..=3 {
        horizontal_layout.push(Layout::horizontal([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(3)
        ]).split(vertical_layout[i]).to_vec());
    }
    vec![horizontal_layout[0][1], horizontal_layout[1][1], horizontal_layout[2][1]]
}

fn calc_layout_right(chunk: Rect) -> Vec<Rect> {
    let chunks_right = Layout::vertical([
        Constraint::Length(8),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(4),
        Constraint::Fill(1),
    ]).split(chunk);
    // Further subdivision to horizontally narrow down elements
    let mut chunks_button = Vec::with_capacity(3);
    for i in 1..=3 {
        chunks_button.push(Layout::horizontal([
            Constraint::Ratio(1,5),
            Constraint::Fill(1),
            Constraint::Ratio(1,5),
        ]).split(chunks_right[i]));
    }
    vec![
        chunks_right[0], 
        chunks_button[0][1], 
        chunks_button[1][1], 
        chunks_button[2][1], 
        chunks_right[4], 
        chunks_right[5]
    ]
}

fn calc_layout_search(chunk: Rect) -> Vec<Rect> {
    let vertical_layout = Layout::vertical([
        Constraint::Ratio(1, 20),
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Ratio(1, 20),
    ]).split(chunk);
    let horizontal_layout = [
        Layout::horizontal([
            Constraint::Ratio(1, 20),
            Constraint::Length(2),
            Constraint::Fill(1),
            Constraint::Length(2),
            Constraint::Ratio(1, 20),
        ]).split(vertical_layout[1]).to_vec(), 
        Layout::horizontal([
            Constraint::Ratio(1, 20),
            Constraint::Length(5),
            Constraint::Ratio(6, 10),
            Constraint::Ratio(2, 10),
            Constraint::Ratio(2, 10),
            Constraint::Length(3),
            Constraint::Length(2),
        ]).split(vertical_layout[2]).to_vec()];
    vec![
        horizontal_layout[0][2], 
        horizontal_layout[1][1], horizontal_layout[1][2], horizontal_layout[1][3], horizontal_layout[1][4], horizontal_layout[1][5]
    ]
}

fn calc_layout_actions(chunk: Rect) -> Vec<Rect> {
    let vertical_layout = Layout::vertical([
        Constraint::Ratio(1, 8),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Fill(1),
    ]).split(chunk);
    let mut horizontal_layout = Vec::with_capacity(3);
        horizontal_layout.push(Layout::horizontal([
            Constraint::Ratio(1, 20),
            Constraint::Fill(1),
            Constraint::Ratio(1, 20),
        ]).split(vertical_layout[1]).to_vec());
    for i in 2..=3 {
        horizontal_layout.push(Layout::horizontal([
            Constraint::Ratio(1, 20),
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Ratio(1, 20),
        ]).split(vertical_layout[i]).to_vec());
    }
    vec![horizontal_layout[0][1], 
        horizontal_layout[1][1], horizontal_layout[1][2], 
        horizontal_layout[2][1], horizontal_layout[2][2], horizontal_layout[2][3], horizontal_layout[2][4]
    ]
}