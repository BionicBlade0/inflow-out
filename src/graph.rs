use std::io;

// use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal,
    Frame,
    buffer::Buffer,
    layout::Rect,
    layout::{Constraint::Length, Layout},
    prelude::Color,
    style::Stylize,
    // text::Line,
    widgets::{
        Block, Paragraph, Widget,
        canvas::{Canvas, FilledLine, Line, Rectangle},
    },
};

use std::collections::HashMap;

use crate::network::Network;

#[derive(Debug)]
pub struct App<'a> {
    // counter: u8,
    pub network: Network<'a>,
    pub exit: bool,
}

impl<'a> App<'a> {
    /// runs the application's main loop until the user quits
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> Widget for &App<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // let [map, err] = area.layout(&Layout::vertical([Length(4), Length(4)]));

        let mut x_min = f64::MAX;
        let mut x_max = f64::MIN;
        let mut y_min = f64::MAX;
        let mut y_max = f64::MIN;

        for node in &self.network.nodes {
            let x = node.x as f64;
            let y = node.y as f64;

            if x < x_min {
                x_min = x;
            }

            if y < y_min {
                y_min = y;
            }

            if x > x_max {
                x_max = x;
            }

            if y > y_max {
                y_max = y;
            }
        }

        // Canvas::default()
        //     // .block(Block::bordered().title("Canvas"))
        //     .x_bounds([x_min, x_max])
        //     .y_bounds([y_min, y_max])
        //     .paint(|ctx| {
        //         ctx.draw(&Rectangle::new(
        //             x_min,
        //             y_min,
        //             x_max - x_min,
        //             y_max - y_min,
        //             Color::Red,
        //         ));

        //         for node in &self.network.nodes {
        //             for node_id in node.adjacent_nodes.iter() {
        //                 let n = self.network.find_node(node_id);

        //                 ctx.draw(&Line::new(
        //                     node.x as f64,
        //                     node.y as f64,
        //                     n.x as f64,
        //                     n.y as f64,
        //                     Color::Red,
        //                 ));
        //             }
        //         }
        //     })
        //     .render(map, buf);

        Canvas::default()
            // .block(Block::bordered().title("Canvas"))
            .x_bounds([x_min, x_max])
            .y_bounds([y_min, y_max])
            // .marker(ratatui::symbols::Marker::Braille)
            .paint(|ctx| {
                for node in &self.network.nodes {
                    for node_id in node.adjacent_nodes.iter() {
                        let n = self.network.find_node(node_id);

                        ctx.draw(&Line::new(
                            node.x as f64,
                            node.y as f64,
                            n.x as f64,
                            n.y as f64,
                            Color::Red,
                        ));
                    }
                }
            })
            .render(area, buf);
    }
}
