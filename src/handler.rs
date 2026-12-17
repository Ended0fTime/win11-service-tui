use crate::{App, Button, Actions, UiMode, services::self, render_frame::self};
use ratatui::layout::{Rect, Position};
use crossterm::event::{self, Event, KeyEvent, KeyEventKind, KeyCode, MouseEvent, MouseEventKind, MouseButton};
use anyhow::{Context, Result};

// Text contents Pre-defining
const SERVICES_SAFE:&[&str] = &[
    "Connected User Experiences and Telemetry",
    "Downloaded Maps Manager",
    "Geolocation Service",
    "Microsoft Usage and Quality Insights",
    "Windows Health and Optimized Experiences",
    "Windows Insider Service"
];
const SERVICES_SAFE_SHORT:&[&str] = &[
    "DiagTrack",
    "MapsBroker",
    "lfsvc",
    "wuqisvc",
    "whesvc",
    "wisvc"
];


impl App{ 
    pub fn handle_events(&mut self) -> Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press =>   //KeyEventKind::Release doesnt work on cmd shell
                self.handle_key_event(key_event).with_context(|| format!("handling key event failed:\n{key_event:#?}")),
            Event::Mouse(mouse_event) =>
                self.handle_mouse_event(mouse_event).with_context(|| format!("handling mouse event failed:\n{mouse_event:#?}")),
            _ => Ok(()),
        }
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> Result<()> {
        match self.ui_state {
            UiMode::Search => {
                self.key_event_search(key_event);
            }
            UiMode::Actions => {
                self.key_event_actions(key_event);
            }
            UiMode::Main => {
                self.key_event_main(key_event);
            }
        }
        Ok(())
    }


    fn key_event_search(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Esc => {
                self.ui_state = UiMode::Main;
            },
            KeyCode::Enter => {
                self.convert_search_to_services();
                self.ui_state = UiMode::Main;
            },
            KeyCode::Backspace => {
                self.search_string.pop();
                self.search.name_selected = self.search_services();
            },
            KeyCode::Up => {
                self.scroll_up_search();
            },
            KeyCode::Down => {
                self.scroll_down_search();
            },
            KeyCode::Char(c)  => {
                self.search_string.push(c);
                self.search.name_selected = self.search_services();
            },
            _ => {}
        }
    }

    fn search_services(&mut self) -> Vec<String> {
        self.search.idx = 0;
        self.search.list_state.select(Some(0));
        let query_lower: String = self.search_string.iter().collect();
        let (idx, names) = self.service_info
            .iter()
            .enumerate()
            .filter(|(_, serv)| serv.names.to_lowercase().contains(&query_lower))
            .map(|(idx, serv)| (idx, serv.names.to_owned
                ()))
            .unzip();
        self.search_to_services_idx = idx;
        self.search.count_num = render_frame::cache_list_numbering(self.search_to_services_idx.len());
        names
    }

    fn convert_search_to_services(&mut self) {
        let idx = self.search_to_services_idx[self.search.idx];
        self.services.idx = idx;
        self.services.list_state.select(Some(idx));
    }

    fn key_event_actions(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => {
                self.ui_state = UiMode::Main;
            },
            KeyCode::Enter => {
                self.execute_action();
            },
            KeyCode::Char('1') => {
                self.action_select = Some(Actions::Start);
                self.mouse_pos = Some(Button::ButtonStart);
            },
            KeyCode::Char('2') => {
                self.action_select = Some(Actions::Stop);
                self.mouse_pos = Some(Button::ButtonStop);
            },
            KeyCode::Char('3') => {
                self.action_select = Some(Actions::Auto);
                self.mouse_pos = Some(Button::ButtonAuto);
            },
            KeyCode::Char('4') => {
                self.action_select = Some(Actions::AutoDelayed);
                self.mouse_pos = Some(Button::ButtonAutoDelayed);
            },
            KeyCode::Char('5') => {
                self.action_select = Some(Actions::Manual);
                self.mouse_pos = Some(Button::ButtonManual);
            },
            KeyCode::Char('6') => {
                self.action_select = Some(Actions::Disable);
                self.mouse_pos = Some(Button::ButtonDisable);
            },
            _ => {         
                self.action_select = None;
                self.mouse_pos = None;
            },
        }
    } 

    fn execute_action(&mut self) {
        if self.services.name_selected.is_empty() {
            self.cmd_output_primary = String::new();
            self.cmd_output_secondary = String::from("No service selected.");
            self.ui_state = UiMode::Main;
            return;
        }
        match self.action_select {
            Some(Actions::Start) => {
                self.cmd_output_primary = String::new();
                self.cmd_output_secondary = services::start_services(&self.services.code_selected).unwrap_or_else(|e| e);
                self.update_statuses(&self.services.code_selected.to_owned());
            },
            Some(Actions::Stop) => {
                self.cmd_output_primary = String::new();
                self.cmd_output_secondary = services::stop_services(&self.services.code_selected).unwrap_or_else(|e| e);
                self.update_statuses(&self.services.code_selected.to_owned());
            },
            Some(Actions::Auto) => {
                self.cmd_output_primary = String::new();
                self.cmd_output_secondary = services::enable_auto(&self.services.code_selected).unwrap_or_else(|e| e);
                self.update_statuses(&self.services.code_selected.to_owned());
            },
            Some(Actions::AutoDelayed) => {
                self.cmd_output_primary = String::new();
                self.cmd_output_secondary = services::enable_auto_delayed(&self.services.code_selected).unwrap_or_else(|e| e);
                self.update_statuses(&self.services.code_selected.to_owned());
            },
            Some(Actions::Manual) => {
                self.cmd_output_primary = String::new();
                self.cmd_output_secondary = services::enable_manual(&self.services.code_selected).unwrap_or_else(|e| e);
                self.update_statuses(&self.services.code_selected.to_owned());
            },
            Some(Actions::Disable) => {
                self.cmd_output_primary = services::stop_services(&self.services.code_selected).unwrap_or_else(|e| e);
                self.cmd_output_secondary = services::disable_services(&self.services.code_selected).unwrap_or_else(|e| e);
                self.update_statuses(&self.services.code_selected.to_owned());
            },
            None => {
                self.cmd_output_primary = String::new();
                self.cmd_output_secondary = String::from("No option selected.");
            },
        }
        self.ui_state = UiMode::Main;
    }

    fn update_statuses(&mut self, code_selected: &[String]) {
        for (i, code) in code_selected.iter().enumerate() {
            self.service_info[self.services.idx_selected[i]].status = services::update_service_status(code);
            self.service_info[self.services.idx_selected[i]].start_type = services::update_service_start_type(code);
        }
    }
    
    fn key_event_main(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Esc| KeyCode::Char('q') | KeyCode::Char('Q') => {
                self.exit()
            },
            KeyCode::Up => {
                self.scroll_up();
            },
            KeyCode::Down => {
                self.scroll_down();
            },
            KeyCode::Char('e') | KeyCode::Char('E') | KeyCode::Enter => {
                let selection = &self.service_info[self.services.idx].names.to_string();
                if !check_dupe(&self.services.name_selected, selection) {
                    self.services.name_selected.push((self.service_info[self.services.idx].names).to_string());
                    self.services.code_selected.push((self.service_info[self.services.idx].codes).to_string());
                    self.services.idx_selected.push(self.services.idx);
                }
            },
            KeyCode::Char('r') | KeyCode::Char('R') => {
                self.services.name_selected.pop();
                self.services.code_selected.pop();
                self.services.idx_selected.pop();
            },
            KeyCode::Char('f') | KeyCode::Char('F') => {
                self.ui_state = UiMode::Search;
                self.search.name_selected = self.search_services();
            },
            KeyCode::Char('1') => {
                self.mouse_pos = Some(Button::Button1);
                self.select_telemetry();
            },
            KeyCode::Char('2') => {
                self.mouse_pos = Some(Button::Button2);
                self.selection_reset();
            },      
            KeyCode::Char('a') | KeyCode::Char('A') => {
                self.ui_state = UiMode::Actions;
            },
            KeyCode::Char('z') | KeyCode::Char('Z') => {
                match self.sort_name_count {
                    0 => {
                        self.sort_service_name();
                        self.sort_name_count += 1;
                    }
                    1 => {
                        self.sort_desc_service_name();
                        self.sort_name_count += 1;
                    }
                    2 => {
                        self.sort_service_code();
                        self.sort_name_count = 0;
                    }
                    _ => {
                        eprintln!("Welp something went wrong on sorting algo order.");
                    }
                }
            },    
            KeyCode::Char('x') | KeyCode::Char('X') => {
                match self.sort_code_count {
                    0 => {
                        self.sort_service_code();
                        self.sort_code_count += 1;
                    }
                    1 => {
                        self.sort_desc_service_code();
                        self.sort_code_count += 1;
                    }
                    2 => {
                        self.sort_service_code();
                        self.sort_code_count = 0;
                    }
                    _ => {
                        eprintln!("Welp something went wrong on sorting algo order.");
                    }
                }
            },            
            KeyCode::Char('c') | KeyCode::Char('C') => {
                match self.sort_start_type_count {
                    0 => {
                        self.sort_service_start_type();
                        self.sort_start_type_count += 1;
                    }
                    1 => {
                        self.sort_desc_service_start_type();
                        self.sort_start_type_count += 1;
                    }
                    2 => {
                        self.sort_service_code();
                        self.sort_start_type_count = 0;
                    }
                    _ => {
                        eprintln!("Welp something went wrong on sorting algo order.");
                    }
                }
            },            
            KeyCode::Char('v') | KeyCode::Char('V') => {
                match self.sort_status_count {
                    0 => {
                        self.sort_service_status();
                        self.sort_status_count += 1;
                    }
                    1 => {
                        self.sort_desc_service_status();
                        self.sort_status_count += 1;
                    }
                    2 => {
                        self.sort_service_code();
                        self.sort_status_count = 0;
                    }
                    _ => {
                        eprintln!("Welp something went wrong on sorting algo order.");
                    }
                }
            },                 
            _ => {}
        }            
    }

    fn sort_service_name(&mut self) {
        self.service_info.sort_unstable_by_key(|serv| serv.names.to_lowercase());
    }    
    fn sort_desc_service_name(&mut self) {
        self.service_info.sort_by(|a, b| b.names.cmp(&a.names));
    }
    fn sort_service_code(&mut self) {
        self.service_info.sort_unstable_by_key(|serv| serv.codes.to_lowercase());
    }    
    fn sort_desc_service_code(&mut self) {
        self.service_info.sort_by(|a, b| b.codes.cmp(&a.codes));
    }
    fn sort_service_start_type(&mut self) {
        self.service_info.sort_unstable_by_key(|serv| serv.start_type.to_lowercase());
    }   
    fn sort_desc_service_start_type(&mut self) {
        self.service_info.sort_by(|a, b| b.start_type.cmp(&a.start_type));
    }
    fn sort_service_status(&mut self) {
        self.service_info.sort_unstable_by_key(|serv| serv.status.to_lowercase());
    }    
    fn sort_desc_service_status(&mut self) {
        self.service_info.sort_by(|a, b| b.status.cmp(&a.status));
    }

    fn handle_mouse_event(&mut self, mouse_event: MouseEvent) -> Result<()> {
        match self.ui_state {
            UiMode::Search => {
                match mouse_event.kind {
                    MouseEventKind::ScrollUp => {
                        self.scroll_up_search();
                    },
                    MouseEventKind::ScrollDown => {
                        self.scroll_down_search();
                    },
                    _ => {}
                }
            }
            UiMode::Actions => {
                match mouse_event.kind {
                    // Button 
                    MouseEventKind::Down(MouseButton::Left) => {
                        self.check_click_pos_actions(mouse_event);
                    },
                    MouseEventKind::ScrollUp => {
                        self.scroll_up();
                    },
                    MouseEventKind::ScrollDown => {
                        self.scroll_down();
                    },
                    _ => {}
                }
            }
            UiMode::Main => {
                match mouse_event.kind {
                    // Button 
                    MouseEventKind::Down(MouseButton::Left) => {
                        self.check_click_pos(mouse_event);
                    },
                    MouseEventKind::ScrollUp => {
                        self.scroll_up();
                    },
                    MouseEventKind::ScrollDown => {
                        self.scroll_down();
                    },
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn check_click_pos(&mut self, mouse_event: MouseEvent) {
        if is_inside(self.layout.chunks_right[1], mouse_event.column, mouse_event.row) {
            self.mouse_pos = Some(Button::Button1);
            self.select_telemetry();
        }
        else if is_inside(self.layout.chunks_right[2], mouse_event.column, mouse_event.row) {
            self.mouse_pos = Some(Button::Button2);
            self.selection_reset();
        }
    }

    fn selection_reset(&mut self) {
        if !self.services.name_selected.is_empty() {
            self.services.name_selected.clear();
            self.services.code_selected.clear();
        }
    }
    
    fn select_telemetry(&mut self) {
        if self.services.name_selected.is_empty() {
            self.services.name_selected.extend(SERVICES_SAFE.iter().map(|x| x.to_string()));
            self.services.code_selected.extend(SERVICES_SAFE_SHORT.iter().map(|x| x.to_string()));
            let codes = self.services.code_selected.to_owned();
            let idx_telemetry = self.service_info
                .iter()
                .enumerate()
                .filter_map(|(idx, s)| codes.iter().any(|code| s.codes.eq_ignore_ascii_case(code)).then_some(idx)).collect();
            self.services.idx_selected = idx_telemetry;
        }
    }
    
    fn check_click_pos_actions(&mut self, mouse_event: MouseEvent) {
        if is_inside(self.layout.chunks_actions[1], mouse_event.column, mouse_event.row) {
            self.mouse_pos = Some(Button::ButtonStart);
            self.action_select = Some(Actions::Start);
        }
        if is_inside(self.layout.chunks_actions[2], mouse_event.column, mouse_event.row) {
            self.mouse_pos = Some(Button::ButtonStop);
            self.action_select = Some(Actions::Stop);
        }
        if is_inside(self.layout.chunks_actions[3], mouse_event.column, mouse_event.row) {
            self.mouse_pos = Some(Button::ButtonAuto);
            self.action_select = Some(Actions::Auto);
        }
        else if is_inside(self.layout.chunks_actions[4], mouse_event.column, mouse_event.row) {
            self.mouse_pos = Some(Button::ButtonAutoDelayed);
            self.action_select = Some(Actions::AutoDelayed);
        }
        if is_inside(self.layout.chunks_actions[5], mouse_event.column, mouse_event.row) {
            self.mouse_pos = Some(Button::ButtonManual);
            self.action_select = Some(Actions::Manual);
        }
        if is_inside(self.layout.chunks_actions[6], mouse_event.column, mouse_event.row) {
            self.mouse_pos = Some(Button::ButtonDisable);
            self.action_select = Some(Actions::Disable);
        }
    }

    fn scroll_up(&mut self) {
        if self.services.idx > 0 {
            self.services.idx = self.services.idx.saturating_sub(1);
            self.services.list_state.select_previous();
        }
        else {
            self.services.idx = self.service_info.len() - 1;
            self.services.list_state.select_last();
        }
    }

    fn scroll_down(&mut self) {
        if check_scrollbar_within_bounds(self.service_info.len(), self.services.idx) {
            self.services.idx = self.services.idx.saturating_add(1);
            self.services.list_state.select_next();
        }
        else {
            self.services.idx = 0;
            self.services.list_state.select_first();
        }
    }

    fn scroll_up_search(&mut self) {
        if self.search_to_services_idx.is_empty() {
            return;
        }
        if self.search.idx > 0 {
            self.search.idx = self.search.idx.saturating_sub(1);
            self.search.list_state.select_previous();
        }
        else {
            self.search.idx = self.search.name_selected.len() - 1;
            self.search.list_state.select_last();
        }
    }

    fn scroll_down_search(&mut self) {
        if self.search_to_services_idx.is_empty() {
            return;
        }
        if check_scrollbar_within_bounds(self.search.name_selected.len(), self.search.idx) {
            self.search.idx = self.search.idx.saturating_add(1);
            self.search.list_state.select_next();
        }
        else {
            self.search.idx = 0;
            self.search.list_state.select_first();
        }
    }


    fn exit(&mut self) {
        self.exit = true;
    }
}


fn check_scrollbar_within_bounds(len: usize, idx: usize) -> bool {
    idx < len -1    
}

fn is_inside(rect: Rect, col: u16, row: u16) -> bool {
    rect.contains(Position{ x: col, y: row })
}

fn check_dupe(select_list: &[String], selection: &String) -> bool {
    select_list.contains(selection)
}
